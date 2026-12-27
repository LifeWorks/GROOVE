// G2 local broad phase. Inputs already contain the desired projection.
// Counting sort groups original site indices without permuting solver state.
using Index = unsigned;
constexpr int lanes = 256;

extern "C" __global__ void assign_cells(
    const double *xyz, Index n, double width, int x0, int y0, int z0, Index nx, Index ny,
    Index *ids, Index *counts) {
    const Index i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    const Index x = int(floor(xyz[i*3] / width)) - x0;
    const Index y = int(floor(xyz[i*3+1] / width)) - y0;
    const Index z = int(floor(xyz[i*3+2] / width)) - z0;
    const Index id = (z * ny + y) * nx + x;
    ids[i] = id;
    atomicAdd(counts + id, 1u);
}

// Local exclusive prefix sums and one subtotal per block. The host scans
// the progressively smaller arrays of subtotals with this same kernel.
extern "C" __global__ void prefix(
    const Index *counts, Index n, Index *offsets, Index *subtotals) {
    __shared__ Index sums[lanes];
    const Index lane = threadIdx.x, i = blockIdx.x * lanes + lane;
    const Index value = i < n ? counts[i] : 0;
    sums[lane] = value;
    __syncthreads();
    for (Index gap = 1; gap < lanes; gap *= 2) {
        const Index extra = lane >= gap ? sums[lane-gap] : 0;
        __syncthreads();
        sums[lane] += extra;
        __syncthreads();
    }
    if (i < n) offsets[i] = sums[lane] - value;
    if (lane == lanes-1) subtotals[blockIdx.x] = sums[lane];
}

extern "C" __global__ void finish_prefix(Index *offsets, Index n, const Index *blocks) {
    const Index i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n) offsets[i] += blocks[blockIdx.x];
}

extern "C" __global__ void sort_sites(
    const Index *ids, Index n, const Index *offsets, Index *used, Index *order) {
    const Index i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    const Index key = ids[i];
    order[offsets[key] + atomicAdd(used + key, 1u)] = i;
}

// Inclusive axis tests only. Euclidean distance, exclusions, stable order
// and all decisions remain in the Rust engine.
extern "C" __global__ void enumerate_pairs(
    const double *xyz, Index n, double radius, Index nx, Index ny, Index nz,
    const Index *ids, const Index *offsets, const Index *order,
    unsigned long long *total, unsigned long long *pairs, Index capacity) {
    const Index t = blockIdx.x * blockDim.x + threadIdx.x;
    if (t >= n) return;
    const Index i = order[t], key = ids[i];
    const int x = key % nx, y = (key/nx) % ny, z = key/(nx*ny);
    const double px = xyz[3*i], py = xyz[3*i+1], pz = xyz[3*i+2];
    for (int k = max(0, z-1); k <= min(int(nz)-1, z+1); ++k) {
        for (int j = max(0, y-1); j <= min(int(ny)-1, y+1); ++j) {
            // The three adjacent x cells form one contiguous range.
            const Index start = (k*ny + j)*nx;
            const Index stop = offsets[start + min(int(nx), x+2)];
            for (Index s = offsets[start + max(0, x-1)]; s < stop; ++s) {
                const Index b = order[s];
                if (b >= i || fabs(px-xyz[3*b]) > radius ||
                    fabs(py-xyz[3*b+1]) > radius || fabs(pz-xyz[3*b+2]) > radius) continue;
                const auto slot = atomicAdd(total, 1ULL);
                if (slot < capacity) pairs[slot] = (static_cast<unsigned long long>(b) << 32) | i;
            }
        }
    }
}
