use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use zerotrust::{
    crypto::{field::F, triples::TripleSource},
    inference::{tensor::Tensor, ops::SecureOps},
};

fn bench_tensor_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("tensor_operations");
    
    // Test different matrix sizes
    let sizes = vec![2, 4, 8, 16, 32];
    
    for &size in &sizes {
        let elements = size * size;
        let data_a: Vec<F> = (1..=elements).map(|i| F::new(i as u128)).collect();
        let data_b: Vec<F> = (1..=elements).map(|i| F::new((i * 2) as u128)).collect();
        
        let tensor_a = Tensor::from_data(data_a, size, size);
        let tensor_b = Tensor::from_data(data_b, size, size);
        
        group.bench_with_input(BenchmarkId::new("addition", format!("{}x{}", size, size)), &size, |bencher, _| {
            bencher.iter(|| SecureOps::add(&tensor_a, &tensor_b))
        });
        
        group.bench_with_input(BenchmarkId::new("element_wise_mul", format!("{}x{}", size, size)), &size, |bencher, _| {
            bencher.iter(|| {
                let mut triples = TripleSource::new();
                SecureOps::mul(&tensor_a, &tensor_b, &mut triples)
            })
        });
        
        group.bench_with_input(BenchmarkId::new("matrix_mul", format!("{}x{}", size, size)), &size, |bencher, _| {
            bencher.iter(|| {
                let mut triples = TripleSource::new();
                SecureOps::matmul(&tensor_a, &tensor_b, &mut triples)
            })
        });
    }
    
    group.finish();
}

fn bench_mpc_protocols(c: &mut Criterion) {
    let mut group = c.benchmark_group("mpc_protocols");
    
    let tensor_2x2 = Tensor::from_data(vec![F::new(1), F::new(2), F::new(3), F::new(4)], 2, 2);
    let tensor_4x4 = Tensor::from_data((1..=16).map(|i| F::new(i)).collect(), 4, 4);
    let tensor_8x8 = Tensor::from_data((1..=64).map(|i| F::new(i)).collect(), 8, 8);
    
    let test_cases = vec![
        ("2x2", tensor_2x2),
        ("4x4", tensor_4x4), 
        ("8x8", tensor_8x8),
    ];
    
    for (name, tensor) in test_cases {
        group.bench_with_input(BenchmarkId::new("secure_computation_pipeline", name), &name, |bencher, _| {
            bencher.iter(|| {
                let mut triples = TripleSource::new();
                
                // Simulate a computation pipeline: A * A + A
                let squared = SecureOps::matmul(&tensor, &tensor, &mut triples);
                SecureOps::add(&squared, &tensor)
            })
        });
    }
    
    group.finish();
}

fn bench_triple_consumption(c: &mut Criterion) {
    let mut group = c.benchmark_group("triple_consumption");
    
    let sizes = vec![10, 50, 100, 500, 1000];
    
    for &count in &sizes {
        group.bench_with_input(BenchmarkId::new("generate_triples", count), &count, |bencher, &count| {
            bencher.iter(|| {
                let mut source = TripleSource::new();
                for _ in 0..count {
                    source.next();
                }
            })
        });
    }
    
    group.finish();
}

fn bench_tensor_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("tensor_creation");
    
    let sizes = vec![10, 50, 100, 500];
    
    for &size in &sizes {
        let elements = size * size;
        
        group.bench_with_input(BenchmarkId::new("zeros", format!("{}x{}", size, size)), &size, |bencher, &size| {
            bencher.iter(|| Tensor::<F>::zeros(size, size))
        });
        
        group.bench_with_input(BenchmarkId::new("ones", format!("{}x{}", size, size)), &size, |bencher, &size| {
            bencher.iter(|| Tensor::<F>::ones(size, size))
        });
        
        group.bench_with_input(BenchmarkId::new("from_data", format!("{}x{}", size, size)), &size, |bencher, &size| {
            let data: Vec<F> = (1..=elements).map(|i| F::new(i as u128)).collect();
            bencher.iter(|| Tensor::from_data(data.clone(), size, size))
        });
    }
    
    group.finish();
}

criterion_group!(
    mpc_benches,
    bench_tensor_operations,
    bench_mpc_protocols,
    bench_triple_consumption,
    bench_tensor_creation
);
criterion_main!(mpc_benches);