use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

use sfsu::{buckets::Bucket, contexts::User};

fn criterion_benchmark(c: &mut Criterion) {
    let ctx = User::new().unwrap();
    let buckets = Bucket::list_all(&ctx).unwrap();
    let biggest_bucket = buckets
        .iter()
        .max_by_key(|bucket| bucket.manifests().unwrap_or_default())
        .unwrap_or_else(|| &buckets[0]);

    c.bench_function("check if every bucket is used", |b| {
        b.iter_batched(
            || biggest_bucket.clone(),
            |bucket| {
                black_box(bucket.is_used(&ctx).unwrap());
            },
            criterion::BatchSize::SmallInput,
        )
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
