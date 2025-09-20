use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use zerotrust::crypto::{
    field::F,
    shares::{shamir_split, shamir_reconstruct, additive_split, additive_reconstruct},
    triples::TripleSource,
    fixed::{encode_f64_to_f, decode_f_to_f64},
};
use rand::rngs::StdRng;
use rand::SeedableRng;

fn bench_field_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("field_operations");
    
    let a = F::new(12345);
    let b = F::new(67890);
    
    group.bench_function("addition", |bencher| {
        bencher.iter(|| a.add(b))
    });
    
    group.bench_function("multiplication", |bencher| {
        bencher.iter(|| a.mul(b))
    });
    
    group.bench_function("inverse", |bencher| {
        bencher.iter(|| a.inv())
    });
    
    group.finish();
}

fn bench_secret_sharing(c: &mut Criterion) {
    let mut group = c.benchmark_group("secret_sharing");
    let mut rng = StdRng::seed_from_u64(12345);
    let secret = F::new(42);
    
    // Benchmark Shamir's Secret Sharing with different parameters
    for &n in &[3, 5, 10, 20] {
        let k = (n + 1) / 2; // majority threshold
        
        group.bench_with_input(BenchmarkId::new("shamir_split", n), &n, |bencher, &n| {
            bencher.iter(|| {
                let mut local_rng = rng.clone();
                shamir_split(secret, n, k, &mut local_rng)
            })
        });
        
        let shares = shamir_split(secret, n, k, &mut rng);
        group.bench_with_input(BenchmarkId::new("shamir_reconstruct", k), &k, |bencher, &k| {
            bencher.iter(|| shamir_reconstruct(&shares[0..k]))
        });
    }
    
    // Benchmark Additive Secret Sharing
    for &n in &[3, 5, 10, 20] {
        group.bench_with_input(BenchmarkId::new("additive_split", n), &n, |bencher, &n| {
            bencher.iter(|| {
                let mut local_rng = rng.clone();
                additive_split(secret, n, &mut local_rng)
            })
        });
        
        let shares = additive_split(secret, n, &mut rng);
        group.bench_with_input(BenchmarkId::new("additive_reconstruct", n), &n, |bencher, _| {
            bencher.iter(|| additive_reconstruct(&shares.parts))
        });
    }
    
    group.finish();
}

fn bench_beaver_triples(c: &mut Criterion) {
    let mut group = c.benchmark_group("beaver_triples");
    
    group.bench_function("triple_generation", |bencher| {
        bencher.iter(|| {
            let mut source = TripleSource::new();
            source.next()
        })
    });
    
    group.bench_function("batch_triple_generation_100", |bencher| {
        bencher.iter(|| {
            let mut source = TripleSource::new();
            for _ in 0..100 {
                source.next();
            }
        })
    });
    
    group.finish();
}

fn bench_fixed_point(c: &mut Criterion) {
    let mut group = c.benchmark_group("fixed_point");
    
    let test_values = vec![0.0, 1.0, -1.0, 3.14159, -2.71828, 1000.5, -999.9];
    
    group.bench_function("encode", |bencher| {
        bencher.iter(|| {
            for &val in &test_values {
                encode_f64_to_f(val);
            }
        })
    });
    
    let encoded_values: Vec<F> = test_values.iter().map(|&x| encode_f64_to_f(x)).collect();
    
    group.bench_function("decode", |bencher| {
        bencher.iter(|| {
            for &encoded in &encoded_values {
                decode_f_to_f64(encoded);
            }
        })
    });
    
    group.finish();
}

criterion_group!(
    crypto_benches,
    bench_field_operations,
    bench_secret_sharing,
    bench_beaver_triples,
    bench_fixed_point
);
criterion_main!(crypto_benches);