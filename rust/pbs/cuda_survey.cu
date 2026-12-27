// G0. Fixed independent FP64 multiply-adds, without file or model input.
#include <cuda_runtime.h>
#include <cmath>
#include <cstdio>
#include <cstdlib>

static void check(cudaError_t code) {
    if (code != cudaSuccess) {
        std::fprintf(stderr, "%s\n", cudaGetErrorString(code));
        std::exit(1);
    }
}

constexpr int rounds = 2048;
__global__ void arithmetic(double *out) {
    const int index = blockDim.x * blockIdx.x + threadIdx.x;
    double x = index, y = index + 1, z = index + 2, w = index + 3;
    for (int n = 0; n < rounds; ++n) {
        x = __fma_rn(x, 0.999991, 1.);
        y = __fma_rn(y, 0.999993, 2.);
        z = __fma_rn(z, 0.999995, 3.);
        w = __fma_rn(w, 0.999997, 4.);
    }
    out[index] = x + y + z + w;
}

int main() {
    int count;
    check(cudaGetDeviceCount(&count));
    std::printf("Visible devices %d\n", count);
    if (count != 1) return 2;
    cudaDeviceProp props;
    check(cudaGetDeviceProperties(&props, 0));
    std::printf("Device %s architecture %d.%d SMs %d\n", props.name, props.major, props.minor, props.multiProcessorCount);
    const int blocks = props.multiProcessorCount * 16, threads = 256;
    double *out;
    check(cudaMalloc(&out, blocks * threads * sizeof(double)));
    cudaEvent_t begin, end;
    check(cudaEventCreate(&begin));
    check(cudaEventCreate(&end));
    for (int rep = 0; rep < 4; ++rep) {
        check(cudaEventRecord(begin));
        arithmetic<<<blocks, threads>>>(out);
        check(cudaEventRecord(end));
        check(cudaEventSynchronize(end));
        float ms;
        check(cudaEventElapsedTime(&ms, begin, end));
        std::printf("FP64 trial %d time_ms %.6f GFLOP_s %.3f\n", rep, ms, 8. * rounds * blocks * threads / ms / 1e6);
    }
    double first;
    check(cudaMemcpy(&first, out, sizeof(first), cudaMemcpyDeviceToHost));
    double sum = 0.;
    for (int i = 0; i < 4; ++i) {
        double v = i;
        const double factor[] = {0.999991, 0.999993, 0.999995, 0.999997};
        for (int n = 0; n < rounds; ++n) v = std::fma(v, factor[i], i + 1.);
        sum += v;
    }
    if (first != sum) return 3;
    check(cudaEventDestroy(begin));
    check(cudaEventDestroy(end));
    check(cudaFree(out));
}
