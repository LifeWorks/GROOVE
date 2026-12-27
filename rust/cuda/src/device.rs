//! The G2 experiment exchanges positions and candidate indices only.
use cudarc::{
    driver::{CudaContext, CudaFunction, CudaSlice, CudaStream, LaunchConfig, PushKernelArg},
    nvrtc::Ptx,
};
use nerdss_rs::{
    batch::{CandidateSearch, Site},
    workers::{Job, Workers},
};
use std::{
    fmt,
    path::Path,
    sync::{Arc, Mutex},
    time::Instant,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub calls: u64,
    pub candidates: u64,
    pub prepare_ns: u128,
    pub upload_ns: u128,
    pub sort_ns: u128,
    pub enumerate_ns: u128,
    pub download_ns: u128,
}

pub struct Device {
    stream: Arc<CudaStream>,
    assign: CudaFunction,
    prefix: CudaFunction,
    finish: CudaFunction,
    sort: CudaFunction,
    pairs: CudaFunction,
    stats: Mutex<Stats>,
}

impl fmt::Debug for Device {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CUDA counting sort")
    }
}

// All kernels use one-dimensional 256-thread blocks on the same stream.
// Arguments are in the order of the corresponding definition in search.cu.
macro_rules! launch {
    ($owner:expr, $function:ident, $n:expr, $($arg:expr),+ $(,)?) => {{
        let mut args = $owner.stream.launch_builder(&$owner.$function);
        $(args.arg($arg);)+
        let cfg = LaunchConfig {
            grid_dim: ($n.div_ceil(256), 1, 1),
            block_dim: (256, 1, 1),
            shared_mem_bytes: 0,
        };
        unsafe { args.launch(cfg) }?;
    }};
}

impl Device {
    pub fn new(ptx: &Path) -> Result<Self> {
        let context = CudaContext::new(0)?;
        println!("Device {}", context.name()?);
        let stream = context.default_stream();
        let module = context.load_module(Ptx::from_file(ptx))?;
        let this = Self {
            stream,
            assign: module.load_function("assign_cells")?,
            prefix: module.load_function("prefix")?,
            finish: module.load_function("finish_prefix")?,
            sort: module.load_function("sort_sites")?,
            pairs: module.load_function("enumerate_pairs")?,
            stats: Mutex::new(Stats::default()),
        };
        this.stream.synchronize()?;
        Ok(this)
    }

    pub fn take_stats(&self) -> Stats {
        std::mem::take(&mut *self.stats.lock().expect("probe statistics"))
    }

    fn scan(&self, counts: &CudaSlice<u32>) -> Result<CudaSlice<u32>> {
        let n = u32::try_from(counts.len())?;
        let blocks = n.div_ceil(256);
        let mut offsets = self.stream.alloc_zeros::<u32>(counts.len())?;
        let mut subtotals = self.stream.alloc_zeros::<u32>(blocks as usize)?;
        launch!(self, prefix, n, counts, &n, &mut offsets, &mut subtotals);
        if blocks > 1 {
            let partial = self.scan(&subtotals)?;
            launch!(self, finish, n, &mut offsets, &n, &partial);
        }
        Ok(offsets)
    }

    fn enumerate(&self, sites: &[Site], radius: f64) -> Result<Vec<[u32; 2]>> {
        let start = Instant::now();
        if sites.len() < 2 {
            return Ok(vec![]);
        }
        if sites.len() > 1_048_576 || !(radius > 0. && radius.is_finite()) {
            return Err("unsupported G2 batch or cutoff".into());
        }
        let mut width = f64::from_bits(((radius.to_bits() >> 52) + 1) << 52);
        if !width.is_finite() {
            return Err("unsupported G2 cell width".into());
        }
        let n = sites.len() as u32;
        let mut xyz = Vec::with_capacity(3 * sites.len());
        let mut low = [f64::INFINITY; 3];
        let mut high = [f64::NEG_INFINITY; 3];
        for site in sites {
            for (axis, x) in site.position.into_iter().enumerate() {
                if !x.is_finite() {
                    return Err("non-finite position".into());
                }
                xyz.push(x);
                low[axis] = low[axis].min(x);
                high[axis] = high[axis].max(x);
            }
        }
        // A large box may be much wider than the exclusion radius.
        // Enlarging a power-of-two cell preserves the 27-cell cover.
        // Every point pair still undergoes the original axis tests.
        for axis in 0..3 {
            while high[axis] - low[axis] > 256. * width {
                width *= 2.;
            }
        }
        let mut origin = [0_i32; 3];
        let mut shape = [0_u32; 3];
        let mut cells = 1;
        for i in 0..3 {
            let first = (low[i] / width).floor();
            let last = (high[i] / width).floor();
            if first < i32::MIN as f64 || last > i32::MAX as f64 || last - first >= 33_554_432. {
                return Err("G2 requires a compact integer grid".into());
            }
            origin[i] = first as i32;
            shape[i] = (last - first + 1.) as u32;
            cells *= u64::from(shape[i]);
            if cells > 33_554_432 {
                return Err("G2 dense grid exceeds 2^25 cells".into());
            }
        }
        let [x0, y0, z0] = origin;
        let [nx, ny, nz] = shape;
        let cells = cells as usize;
        let prepare_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        let coords = self.stream.clone_htod(&xyz)?;
        self.stream.synchronize()?;
        let upload_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        let mut ids = self.stream.alloc_zeros::<u32>(sites.len())?;
        // The extra zero count yields the end offset for the final cell.
        let mut counts = self.stream.alloc_zeros::<u32>(cells + 1)?;
        launch!(
            self,
            assign,
            n,
            &coords,
            &n,
            &width,
            &x0,
            &y0,
            &z0,
            &nx,
            &ny,
            &mut ids,
            &mut counts
        );
        let offsets = self.scan(&counts)?;
        self.stream.memset_zeros(&mut counts)?;
        let mut order = self.stream.alloc_zeros::<u32>(sites.len())?;
        launch!(self, sort, n, &ids, &n, &offsets, &mut counts, &mut order);
        self.stream.synchronize()?;
        let sort_ns = start.elapsed().as_nanos();
        let mut enumerate_ns = 0;
        let mut download_ns = 0;
        let mut capacity = n.max(256);
        let output: Vec<[u32; 2]> = loop {
            let start = Instant::now();
            let mut tally = self.stream.alloc_zeros::<u64>(1)?;
            let mut pairs = self.stream.alloc_zeros::<u64>(capacity as usize)?;
            launch!(
                self, pairs, n, &coords, &n, &radius, &nx, &ny, &nz, &ids, &offsets, &order,
                &mut tally, &mut pairs, &capacity
            );
            self.stream.synchronize()?;
            enumerate_ns += start.elapsed().as_nanos();
            let start = Instant::now();
            let total = self.stream.clone_dtoh(&tally)?[0];
            if total > 16_777_216 {
                return Err("G2 experiment limited to 2^24 candidate pairs".into());
            }
            if total > u64::from(capacity) {
                capacity = total as u32;
                download_ns += start.elapsed().as_nanos();
                continue;
            }
            let host = if total == 0 {
                Vec::new()
            } else {
                self.stream.clone_dtoh(&pairs.slice(..total as usize))?
            };
            let result = host
                .into_iter()
                .map(|v| [(v >> 32) as u32, v as u32])
                .collect();
            self.stream.synchronize()?;
            download_ns += start.elapsed().as_nanos();
            break result;
        };
        let mut stats = self.stats.lock().expect("probe statistics");
        stats.calls += 1;
        stats.candidates += output.len() as u64;
        stats.prepare_ns += prepare_ns;
        stats.upload_ns += upload_ns;
        stats.sort_ns += sort_ns;
        stats.enumerate_ns += enumerate_ns;
        stats.download_ns += download_ns;
        Ok(output)
    }
}

impl CandidateSearch for Device {
    fn candidates(
        &self,
        sites: &[Site],
        cutoff: f64,
    ) -> std::result::Result<Vec<[u32; 2]>, String> {
        self.enumerate(sites, cutoff).map_err(|e| e.to_string())
    }
}

impl Workers for Device {
    fn width(&self) -> usize {
        1
    }
    fn execute(&self, jobs: Vec<Job<'_>>) {
        for job in jobs {
            job();
        }
    }
    fn candidate_search(&self) -> Option<&dyn CandidateSearch> {
        Some(self)
    }
}
