//! Benchmark adapted from the shredder crate, released under MIT license. Src: https://github.com/Others/shredder/blob/266de5a3775567463ee82febc42eed1c9a8b6197/benches/shredder_benchmark.rs

use criterion::BenchmarkGroup;
use criterion::measurement::Measurement;
use std::sync::Mutex;
use std::{hint::black_box, sync::PoisonError};

use dumpster::{Trace, sync::*};

// BENCHMARK 3: Same as benchmark 2, but with parent pointers. Added by rust-cc

fn count_binary_trees_with_parent(max_size: usize) -> Vec<usize> {
    dumpster::sync::set_collect_condition(dumpster::sync::default_collect_condition);

    let mut res = Vec::new();
    {
        let min_size = 4;

        for depth in (min_size..max_size).step_by(2) {
            let iterations = 1 << (max_size - depth + min_size);
            let mut check = 0;

            for _ in 1..=iterations {
                check += (TreeNodeWithParent::new(depth)).check();
            }

            res.push(check);
        }
    }
    collect();
    res
}

#[derive(Trace)]
enum TreeNodeWithParent {
    Root {
        left: Gc<TreeNodeWithParent>,
        right: Gc<TreeNodeWithParent>,
    },
    Nested {
        parent: Mutex<Option<Gc<TreeNodeWithParent>>>,
        left: Gc<TreeNodeWithParent>,
        right: Gc<TreeNodeWithParent>,
    },
    End,
}

impl TreeNodeWithParent {
    fn new(depth: usize) -> Gc<Self> {
        if depth == 0 {
            return Gc::new(Self::End);
        }

        let root = Gc::new(Self::Root {
            left: Self::new_nested(depth - 1),
            right: Self::new_nested(depth - 1),
        });

        if let Self::Root { left, right } = &*root {
            if let Self::Nested { parent, .. } = &**left {
                *parent.lock().unwrap_or_else(PoisonError::into_inner) = Some(root.clone());
            }

            if let Self::Nested { parent, .. } = &**right {
                *parent.lock().unwrap_or_else(PoisonError::into_inner) = Some(root.clone());
            }
        }

        root
    }

    fn new_nested(depth: usize) -> Gc<Self> {
        if depth == 0 {
            return Gc::new(Self::End);
        }

        let cc = Gc::new(Self::Nested {
            left: Self::new_nested(depth - 1),
            right: Self::new_nested(depth - 1),
            parent: Mutex::new(None),
        });

        if let Self::Nested { left, right, .. } = &*cc {
            if let Self::Nested { parent, .. } = &**left {
                *parent.lock().unwrap_or_else(PoisonError::into_inner) = Some(cc.clone());
            }

            if let Self::Nested { parent, .. } = &**right {
                *parent.lock().unwrap_or_else(PoisonError::into_inner) = Some(cc.clone());
            }
        }

        cc
    }

    fn check(&self) -> usize {
        match self {
            Self::Root { left, right, .. } | Self::Nested { left, right, .. } => {
                left.check() + right.check() + 1
            },
            Self::End => 1,
        }
    }
}

pub fn benchmark_count_binary_trees_with_parent(c: &mut BenchmarkGroup<impl Measurement>) {
    c.bench_function("dumpster (sync)", |b| {
        b.iter_with_large_drop(|| count_binary_trees_with_parent(black_box(11)))
    });
}
