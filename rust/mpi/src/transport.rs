//! Main-thread Open MPI 4 binding. All MPI calls are blocking, and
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
    fn MPI_Init_thread(
        argc: *mut c_int,
        argv: *mut *mut *mut c_char,
        required: c_int,
        provided: *mut c_int,
    ) -> c_int;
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
    fn MPI_Alltoall(
        send: *const c_void,
        n: c_int,
        send_type: Handle,
        recv: *mut c_void,
        per_rank: c_int,
        recv_type: Handle,
        comm: Handle,
    ) -> c_int;
    fn MPI_Alltoallv(
        send: *const c_void,
        counts: *const c_int,
        displacements: *const c_int,
        send_type: Handle,
        recv: *mut c_void,
        sizes: *const c_int,
        offsets: *const c_int,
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
    fn route(&mut self, outgoing: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
        if outgoing.len() != self.size {
            return Err("expected one payload per rank".into());
        }
        let lengths: Vec<_> = outgoing
            .iter()
            .map(|v| (v.len() as u64).to_le_bytes())
            .collect();
        let (send_counts, send_offsets, sent) = layout(&lengths)?;
        let mut incoming = vec![[0u8; 8]; self.size];
        // SAFETY: Each rank exchanges one 8-byte count with each peer.
        // Both buffers have exactly size entries and do not overlap.
        check(unsafe {
            MPI_Alltoall(
                lengths.as_ptr().cast(),
                8,
                byte(),
                incoming.as_mut_ptr().cast(),
                8,
                byte(),
                world(),
            )
        })?;
        let (recv_counts, recv_offsets, received) = layout(&incoming)?;
        let mut pieces = outgoing.into_iter();
        let mut send = pieces.next().ok_or("missing MPI rank")?;
        send.try_reserve_exact(sent.max(1) - send.len())
            .map_err(|e| e.to_string())?;
        for part in pieces {
            send.extend_from_slice(&part);
        }
        if send.is_empty() {
            send.push(0);
        }
        let mut recv = Vec::new();
        recv.try_reserve_exact(received.max(1))
            .map_err(|e| e.to_string())?;
        recv.resize(received.max(1), 0u8);
        // SAFETY: The prefix sums are checked by layout for both buffers.
        // The preceding all-to-all matched each sender count to its receiver.
        // Dummy bytes provide live pointers even for entirely idle ranks.
        check(unsafe {
            MPI_Alltoallv(
                send.as_ptr().cast(),
                send_counts.as_ptr(),
                send_offsets.as_ptr(),
                byte(),
                recv.as_mut_ptr().cast(),
                recv_counts.as_ptr(),
                recv_offsets.as_ptr(),
                byte(),
                world(),
            )
        })?;
        // Workers receive a single packet from rank zero. Move the
        // backing buffer directly when the other messages are empty.
        if received != 0 && recv_counts[0] as usize == received {
            let mut messages = vec![vec![]; self.size];
            messages[0] = recv;
            return Ok(messages);
        }
        Ok(recv_counts
            .iter()
            .zip(recv_offsets)
            .map(|(&n, start)| recv[start as usize..(start + n) as usize].to_vec())
            .collect())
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
pub fn run(threaded: bool, f: impl FnOnce(&mut World) -> Result<()>) -> Result<()> {
    if threaded {
        // Open MPI 4 mpi.h defines MPI_THREAD_FUNNELED as 1. Only
        // the initializing thread may call MPI at this support level.
        const FUNNELED: c_int = 1;
        let mut provided = 0;
        // SAFETY: Initialization is called once before creating any pool.
        // Open MPI accepts null argc/argv and provided is writable.
        check(unsafe {
            MPI_Init_thread(ptr::null_mut(), ptr::null_mut(), FUNNELED, &mut provided)
        })?;
        if provided < FUNNELED {
            abort("hybrid execution requires MPI_THREAD_FUNNELED");
        }
    } else {
        // SAFETY: Open MPI accepts null argc/argv. This binary owns the
        // process-wide MPI lifetime and enters this function once.
        check(unsafe { MPI_Init(ptr::null_mut(), ptr::null_mut()) })?;
    }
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
