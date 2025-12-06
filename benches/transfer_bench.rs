use criterion::{criterion_group, criterion_main, Criterion};

fn bench_copy(c: &mut Criterion) {
    c.bench_function("memcpy-64k", |b| {
        b.iter(|| {
            let a = vec![0u8; 64*1024];
            let mut bbuf = vec![0u8; 64*1024];
            bbuf.copy_from_slice(&a);
        })
    });
}

criterion_group!(benches, bench_copy);
criterion_main!(benches);
