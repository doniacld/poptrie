// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Copyright 2026 Oxide Computer Company

use criterion::{
    black_box, criterion_group, criterion_main, BenchmarkId, Criterion,
};
use poptrie::{Ipv6RoutingTable, Poptrie};
use poptrie_test_util::{
    generate_addrs, generate_table, longest_match_v4, mask_v6,
};

fn bench_lookup(c: &mut Criterion) {
    let mut group = c.benchmark_group("lookup");

    for size in [100, 500, 1000, 5000, 10000] {
        let table = generate_table(size);
        let pt = Poptrie::from(table.clone());
        let addrs = generate_addrs(1000);

        group.bench_with_input(
            BenchmarkId::new("poptrie", size),
            &size,
            |b, _| {
                b.iter(|| {
                    for addr in &addrs {
                        black_box(pt.match_v4(black_box(*addr)));
                    }
                })
            },
        );

        group.bench_with_input(
            BenchmarkId::new("naive", size),
            &size,
            |b, _| {
                b.iter(|| {
                    for addr in &addrs {
                        black_box(longest_match_v4(
                            &table,
                            black_box((*addr).to_be_bytes()),
                        ));
                    }
                })
            },
        );
    }

    group.finish();
}

fn bench_construction(c: &mut Criterion) {
    let mut group = c.benchmark_group("construction");

    for size in [100, 500, 1000, 5000] {
        let table = generate_table(size);

        group.bench_with_input(
            BenchmarkId::new("poptrie", size),
            &size,
            |b, _| {
                b.iter(|| {
                    black_box(Poptrie::from(table.clone()));
                })
            },
        );
    }

    group.finish();
}

fn bench_single_lookup(c: &mut Criterion) {
    let mut group = c.benchmark_group("single_lookup");

    for size in [100, 1000, 10000] {
        let table = generate_table(size);
        let pt = Poptrie::from(table.clone());
        let addr = u32::from_be_bytes([192, 168, 1, 1]);
        let addr_bytes = [192u8, 168, 1, 1];

        group.bench_with_input(
            BenchmarkId::new("poptrie", size),
            &size,
            |b, _| b.iter(|| black_box(pt.match_v4(black_box(addr)))),
        );

        group.bench_with_input(
            BenchmarkId::new("naive", size),
            &size,
            |b, _| {
                b.iter(|| {
                    black_box(longest_match_v4(&table, black_box(addr_bytes)))
                })
            },
        );
    }

    group.finish();
}

/// Generate a deterministic IPv6 routing table with n routes, with prefix
/// lengths ranging from /16 to /128.
fn generate_table_v6(n: usize) -> Ipv6RoutingTable<u32> {
    let mut table = Ipv6RoutingTable::default();
    for i in 0..n {
        let mut addr = [0u8; 16];
        for (j, byte) in addr.iter_mut().enumerate() {
            *byte = ((i * (7 + 6 * j)) % 256) as u8;
        }
        let prefix_len = (16 + (i % 113)) as u8; // /16 to /128
        table.add(mask_v6(addr, prefix_len), prefix_len, i as u32);
    }
    table
}

/// Generate n deterministic IPv6 lookup addresses.
fn generate_addrs_v6(n: usize) -> Vec<u128> {
    (0..n)
        .map(|i| {
            let mut addr = [0u8; 16];
            for (j, byte) in addr.iter_mut().enumerate() {
                *byte = ((i * (31 + 6 * j)) % 256) as u8;
            }
            u128::from_be_bytes(addr)
        })
        .collect()
}

fn bench_lookup_v6(c: &mut Criterion) {
    let mut group = c.benchmark_group("lookup_v6");

    for size in [100, 1000, 10000] {
        let pt = Poptrie::from(generate_table_v6(size));
        let addrs = generate_addrs_v6(1000);

        group.bench_with_input(
            BenchmarkId::new("poptrie", size),
            &size,
            |b, _| {
                b.iter(|| {
                    for addr in &addrs {
                        black_box(pt.match_v6(black_box(*addr)));
                    }
                })
            },
        );
    }

    group.finish();
}

fn bench_construction_v6(c: &mut Criterion) {
    let mut group = c.benchmark_group("construction_v6");

    for size in [100, 1000] {
        let table = generate_table_v6(size);

        group.bench_with_input(
            BenchmarkId::new("poptrie", size),
            &size,
            |b, _| {
                b.iter(|| {
                    black_box(Poptrie::from(table.clone()));
                })
            },
        );
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_lookup,
    bench_construction,
    bench_single_lookup,
    bench_lookup_v6,
    bench_construction_v6
);
criterion_main!(benches);
