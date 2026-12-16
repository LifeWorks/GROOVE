//! Single-threaded Open MPI 4 binding. All MPI calls are blocking, and
//! MPI_BYTE carries only explicit little-endian messages from the solver.
use nerdss_rs::distributed::Exchange;
use std::{
    ffi::{c_char, c_int, c_void},
    marker::PhantomData,
    ptr,
    rc::Rc,
};

type Handle = *mut c_void;
type Result<T> = std::result::Result<T, String>;

unsafe extern "C" {
    static ompi_mpi_comm_world: u8;
    static ompi_mpi_byte: u8;
    fn MPI_Init(argc: *mut c_int, argv: *mut *mut *mut c_char) -> c_int;
    fn MPI_Finalize() -> c_int;
    fn MPI_Comm_size(comm: Handle, size: *mut c_int) -> c_int;
    fn MPI_Comm_rank(comm: Handle, rank: *mut c_int) -> c_int;
    fn MPI_Abort(comm: Handle, code: c_int) -> c_int;
    fn MPI_Allgather(
        send: *const c_void,
        n: c_int,
        send_type: Handle,
        recv: *mut c_void,
        per_rank: c_int,
        recv_type: Handle,
        comm: Handle,
    ) -> c_int;
    fn MPI_Allgatherv(
        send: *const c_void,
        n: c_int,
        send_type: Handle,
        recv: *mut c_void,
        counts: *const c_int,
        displacements: *const c_int,
        recv_type: Handle,
        comm: Handle,
    ) -> c_int;
}

// The handles are opaque addresses. Never read the declared byte or
// dereference either pointer on the Rust side.
fn world() -> Handle {
    ptr::addr_of!(ompi_mpi_comm_world).cast_mut().cast()
}
fn byte() -> Handle {
    ptr::addr_of!(ompi_mpi_byte).cast_mut().cast()
}

fn check(code: c_int) -> Result<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!("MPI error {code}"))
    }
}

pub struct World {
    rank: usize,
    size: usize,
    _main_thread: PhantomData<Rc<()>>,
}

fn layout(lengths: &[[u8; 8]]) -> Result<(Vec<c_int>, Vec<c_int>, usize)> {
    let mut total = 0i32;
    let mut sizes = Vec::with_capacity(lengths.len());
    let mut offsets = Vec::with_capacity(lengths.len());
    for &bytes in lengths {
        let n = c_int::try_from(u64::from_le_bytes(bytes))
            .map_err(|_| "rank message exceeds MPI count")?;
        sizes.push(n);
        offsets.push(total);
        total = total
            .checked_add(n)
            .ok_or("combined messages exceed MPI displacement")?;
    }
    Ok((sizes, offsets, total as usize))
}

impl Exchange for World {
    fn rank(&self) -> usize {
        self.rank
    }
    fn size(&self) -> usize {
        self.size
    }
    fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>> {
        let length = (local.len() as u64).to_le_bytes();
        let mut lengths = vec![[0u8; 8]; self.size];
        // SAFETY: Initialized on this thread. Each of size ranks writes
        // eight bytes into a distinct part of lengths during this call.
        check(unsafe {
            MPI_Allgather(
                length.as_ptr().cast(),
                8,
                byte(),
                lengths.as_mut_ptr().cast(),
                8,
                byte(),
                world(),
            )
        })?;
        let (sizes, offsets, total) = layout(&lengths)?;
        if sizes[self.rank] as usize != local.len() {
            return Err("MPI rank length disagreement".into());
        }
        let mut data = Vec::new();
        data.try_reserve_exact(total).map_err(|e| e.to_string())?;
        data.resize(total, 0u8);
        // SAFETY: layout checked all counts and offsets, including their
        // sum. Both slices live until this collective returns. Local data
        // does not alias the destination and MPI_BYTE has extent one.
        check(unsafe {
            MPI_Allgatherv(
                local.as_ptr().cast(),
                sizes[self.rank],
                byte(),
                data.as_mut_ptr().cast(),
                sizes.as_ptr(),
                offsets.as_ptr(),
                byte(),
                world(),
            )
        })?;
        Ok(sizes
            .iter()
            .zip(offsets)
            .map(|(&n, start)| data[start as usize..(start + n) as usize].to_vec())
            .collect())
    }
}

fn abort(message: &str) -> ! {
    eprintln!("nerdss-rs-mpi: {message}");
    // SAFETY: Called only after successful initialization and before
    // finalization. No outstanding asynchronous requests exist.
    unsafe {
        MPI_Abort(world(), 1);
    }
    std::process::abort()
}

/// Called once from main. The handle cannot escape or move to another thread.
pub fn run(f: impl FnOnce(&mut World) -> Result<()>) -> Result<()> {
    // SAFETY: Open MPI accepts null argc/argv. This binary owns the
    // process-wide MPI lifetime and enters this function once.
    check(unsafe { MPI_Init(ptr::null_mut(), ptr::null_mut()) })?;
    let mut size = 0;
    let mut rank = 0;
    // SAFETY: Both outputs point at initialized writable C integers.
    let setup = unsafe {
        check(MPI_Comm_size(world(), &mut size))
            .and_then(|_| check(MPI_Comm_rank(world(), &mut rank)))
    };
    if let Err(e) = setup {
        abort(&e)
    }
    if rank < 0 || rank >= size {
        abort("invalid MPI rank");
    }
    let mut team = World {
        size: size as usize,
        rank: rank as usize,
        _main_thread: PhantomData,
    };
    if let Err(e) = f(&mut team) {
        abort(&format!("rank {rank}: {e}"));
    }
    // SAFETY: No communicator escapes the callback. All operations were
    // blocking and finalization occurs on the initializing thread.
    check(unsafe { MPI_Finalize() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nonuniform_lengths_and_overflow() {
        let lengths = [0u64, 15, 4].map(u64::to_le_bytes);
        assert_eq!(
            layout(&lengths).unwrap(),
            (vec![0, 15, 4], vec![0, 0, 15], 19)
        );
        assert!(layout(&[u64::MAX.to_le_bytes()]).is_err());
        assert!(layout(&[i32::MAX as u64, 1].map(u64::to_le_bytes)).is_err());
    }
}
