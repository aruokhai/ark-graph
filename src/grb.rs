//! Algebraic engine: hand-written FFI to SuiteSparse:GraphBLAS 10.x, and a store that
//! traverses the DAG with Boolean OR-AND semiring matrix-vector products.
//!
//! `A[i,j] = true` iff transaction `i` produces an output consumed by `j`.
//! Ancestors: `f <- A × f`. Descendants: `f <- Aᵀ × f`. Both are masked by `!visited`.

use crate::{Dir, Store};
use ffi::*;
use std::ptr::null_mut;
use std::sync::Once;

#[allow(non_upper_case_globals, dead_code)]
mod ffi {
    use std::ffi::c_void;
    pub type Info = i32;
    pub type Index = u64;
    /// Every GraphBLAS handle (matrix, vector, type, op, descriptor, global) is an opaque pointer.
    pub type Obj = *mut c_void;

    // Values copied from GraphBLAS.h 10.5.3.
    pub const GrB_NONBLOCKING: i32 = 0;
    pub const GrB_MATERIALIZE: i32 = 1;
    pub const GrB_LIBRARY_VER_MAJOR: i32 = 11;
    pub const GrB_LIBRARY_VER_MINOR: i32 = 12;
    pub const GrB_LIBRARY_VER_PATCH: i32 = 13;
    pub const GxB_FORMAT: i32 = 7002;
    pub const GxB_BY_ROW: i32 = 0;
    pub const GxB_BY_COL: i32 = 1;
    pub const GxB_BURBLE: i32 = 7019;
    pub const GxB_JIT_C_CONTROL: i32 = 7029;
    pub const GxB_JIT_OFF: i32 = 0;
    pub const GxB_NTHREADS: i32 = 7086;

    #[link(name = "graphblas")]
    unsafe extern "C" {
        pub static GrB_BOOL: Obj;
        pub static GrB_LOR: Obj;
        pub static GrB_LAND: Obj;
        pub static GrB_LOR_LAND_SEMIRING_BOOL: Obj;
        pub static GrB_DESC_S: Obj;
        pub static GrB_DESC_RSC: Obj;
        pub static GrB_DESC_RSCT0: Obj;
        pub static GrB_GLOBAL: Obj;
        pub static GrB_ALL: *const Index;

        pub fn GrB_init(mode: i32) -> Info;
        pub fn GrB_Global_set_INT32(g: Obj, value: i32, field: i32) -> Info;
        pub fn GrB_Global_get_INT32(g: Obj, value: *mut i32, field: i32) -> Info;

        pub fn GrB_Matrix_new(a: *mut Obj, ty: Obj, nrows: Index, ncols: Index) -> Info;
        pub fn GrB_Matrix_free(a: *mut Obj) -> Info;
        pub fn GrB_Matrix_set_INT32(a: Obj, value: i32, field: i32) -> Info;
        pub fn GrB_Matrix_setElement_BOOL(c: Obj, x: bool, i: Index, j: Index) -> Info;
        pub fn GrB_Matrix_build_BOOL(
            c: Obj, i: *const Index, j: *const Index, x: *const bool, n: Index, dup: Obj,
        ) -> Info;
        pub fn GrB_Matrix_resize(c: Obj, nrows: Index, ncols: Index) -> Info;
        pub fn GrB_Matrix_wait(a: Obj, mode: i32) -> Info;
        pub fn GxB_Matrix_memoryUsage(size: *mut usize, a: Obj) -> Info;

        pub fn GrB_Vector_new(v: *mut Obj, ty: Obj, n: Index) -> Info;
        pub fn GrB_Vector_free(v: *mut Obj) -> Info;
        pub fn GrB_Vector_build_BOOL(w: Obj, i: *const Index, x: *const bool, n: Index, dup: Obj) -> Info;
        pub fn GrB_Vector_nvals(n: *mut Index, v: Obj) -> Info;
        pub fn GrB_Vector_extractTuples_BOOL(i: *mut Index, x: *mut bool, n: *mut Index, v: Obj) -> Info;
        pub fn GrB_Vector_assign_BOOL(
            w: Obj, mask: Obj, accum: Obj, x: bool, i: *const Index, ni: Index, desc: Obj,
        ) -> Info;
        pub fn GrB_Vector_eWiseMult_BinaryOp(
            w: Obj, mask: Obj, accum: Obj, op: Obj, u: Obj, v: Obj, desc: Obj,
        ) -> Info;
        pub fn GrB_mxv(w: Obj, mask: Obj, accum: Obj, semiring: Obj, a: Obj, u: Obj, desc: Obj) -> Info;
    }
}

// ponytail: panic on GrB error, map to Result if this leaves PoC
#[track_caller]
fn ok(info: Info) {
    assert_eq!(info, 0, "GraphBLAS error {info}");
}

static INIT: Once = Once::new();

/// Starts GraphBLAS once per process: non-blocking mode, JIT off (no runtime kernel
/// compiles, so runs stay reproducible), 1 thread. `ARK_GRB_BURBLE=1` turns on burble,
/// which logs the kernel chosen for each operation.
pub fn init() {
    INIT.call_once(|| unsafe {
        ok(GrB_init(GrB_NONBLOCKING));
        ok(GrB_Global_set_INT32(GrB_GLOBAL, GxB_JIT_OFF, GxB_JIT_C_CONTROL));
        ok(GrB_Global_set_INT32(GrB_GLOBAL, 1, GxB_NTHREADS));
        if std::env::var_os("ARK_GRB_BURBLE").is_some() {
            ok(GrB_Global_set_INT32(GrB_GLOBAL, 1, GxB_BURBLE));
        }
    });
}

fn get(field: i32) -> i32 {
    init();
    let mut v = 0;
    unsafe { ok(GrB_Global_get_INT32(GrB_GLOBAL, &mut v, field)) };
    v
}

pub fn set_threads(n: i32) {
    init();
    unsafe { ok(GrB_Global_set_INT32(GrB_GLOBAL, n, GxB_NTHREADS)) };
}

pub fn threads() -> i32 {
    get(GxB_NTHREADS)
}

pub fn version() -> (i32, i32, i32) {
    (get(GrB_LIBRARY_VER_MAJOR), get(GrB_LIBRARY_VER_MINOR), get(GrB_LIBRARY_VER_PATCH))
}

struct Matrix(Obj);

impl Matrix {
    fn new(n: Index, format: i32) -> Self {
        init();
        let mut m = null_mut();
        unsafe {
            ok(GrB_Matrix_new(&mut m, GrB_BOOL, n, n));
            ok(GrB_Matrix_set_INT32(m, format, GxB_FORMAT));
        }
        Matrix(m)
    }

    fn bytes(&self) -> usize {
        let mut b = 0;
        unsafe { ok(GxB_Matrix_memoryUsage(&mut b, self.0)) };
        b
    }
}

impl Drop for Matrix {
    fn drop(&mut self) {
        unsafe { GrB_Matrix_free(&mut self.0) };
    }
}

pub struct Vector(Obj);

impl Vector {
    fn new(n: Index) -> Self {
        let mut v = null_mut();
        unsafe { ok(GrB_Vector_new(&mut v, GrB_BOOL, n)) };
        Vector(v)
    }

    fn from_indices(n: Index, idx: &[Index]) -> Self {
        let v = Vector::new(n);
        let x = vec![true; idx.len()];
        unsafe { ok(GrB_Vector_build_BOOL(v.0, idx.as_ptr(), x.as_ptr(), idx.len() as Index, GrB_LOR)) };
        v
    }

    fn nvals(&self) -> Index {
        let mut n = 0;
        unsafe { ok(GrB_Vector_nvals(&mut n, self.0)) };
        n
    }
}

impl Drop for Vector {
    fn drop(&mut self) {
        unsafe { GrB_Vector_free(&mut self.0) };
    }
}

/// A stored twice: by column for `A × f` and by row for `Aᵀ × f`. Each product then
/// pushes outward from the frontier's columns instead of scanning every row.
pub struct GrbStore {
    up: Matrix,
    down: Matrix,
    n: Index,
    cap: Index,
}

impl Default for GrbStore {
    fn default() -> Self {
        GrbStore { up: Matrix::new(0, GxB_BY_COL), down: Matrix::new(0, GxB_BY_ROW), n: 0, cap: 0 }
    }
}

impl Store for GrbStore {
    type Set = Vector;

    fn push(&mut self, parents: &[u32]) {
        if self.n == self.cap {
            self.cap = (self.cap * 2).max(1024);
            for m in [&self.up, &self.down] {
                unsafe { ok(GrB_Matrix_resize(m.0, self.cap, self.cap)) };
            }
        }
        for &p in parents {
            for m in [&self.up, &self.down] {
                unsafe { ok(GrB_Matrix_setElement_BOOL(m.0, true, p as Index, self.n)) };
            }
        }
        self.n += 1;
    }

    fn bulk(&mut self, n: u32, edges: &[(u32, u32)]) {
        let n = n as Index;
        *self = GrbStore { up: Matrix::new(n, GxB_BY_COL), down: Matrix::new(n, GxB_BY_ROW), n, cap: n };
        let (i, j): (Vec<Index>, Vec<Index>) = edges.iter().map(|&(p, c)| (p as Index, c as Index)).unzip();
        let x = vec![true; edges.len()];
        for m in [&self.up, &self.down] {
            unsafe {
                ok(GrB_Matrix_build_BOOL(m.0, i.as_ptr(), j.as_ptr(), x.as_ptr(), edges.len() as Index, GrB_LOR))
            };
        }
    }

    fn reach(&self, seeds: &[u32], dir: Dir) -> Vector {
        let (a, desc) = unsafe {
            match dir {
                Dir::Up => (&self.up, GrB_DESC_RSC),
                Dir::Down => (&self.down, GrB_DESC_RSCT0),
            }
        };
        let seeds: Vec<Index> = seeds.iter().map(|&s| s as Index).collect();
        let mut frontier = Vector::from_indices(self.cap, &seeds);
        let mut next = Vector::new(self.cap);
        let visited = Vector::new(self.cap);
        loop {
            // next<!visited, replace> = A(ᵀ) ×.(OR,AND) frontier
            unsafe { ok(GrB_mxv(next.0, visited.0, null_mut(), GrB_LOR_LAND_SEMIRING_BOOL, a.0, frontier.0, desc)) };
            if next.nvals() == 0 {
                return visited;
            }
            // visited<struct(next)> = true
            unsafe { ok(GrB_Vector_assign_BOOL(visited.0, next.0, null_mut(), true, GrB_ALL, self.cap, GrB_DESC_S)) };
            std::mem::swap(&mut frontier, &mut next);
        }
    }

    fn and(&self, a: &Vector, b: &Vector) -> Vector {
        let w = Vector::new(self.cap);
        unsafe { ok(GrB_Vector_eWiseMult_BinaryOp(w.0, null_mut(), null_mut(), GrB_LAND, a.0, b.0, null_mut())) };
        w
    }

    fn members(&self, s: &Vector) -> Vec<u32> {
        let mut n = s.nvals();
        let mut idx = vec![0 as Index; n as usize];
        unsafe { ok(GrB_Vector_extractTuples_BOOL(idx.as_mut_ptr(), null_mut(), &mut n, s.0)) };
        idx.truncate(n as usize);
        idx.into_iter().map(|i| i as u32).collect()
    }

    fn settle(&mut self) {
        for m in [&self.up, &self.down] {
            unsafe { ok(GrB_Matrix_wait(m.0, GrB_MATERIALIZE)) };
        }
    }

    fn bytes(&self) -> usize {
        self.up.bytes() + self.down.bytes()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn grb_links() {
        assert_eq!(super::version().0, 10, "expected SuiteSparse:GraphBLAS 10.x");
        assert_eq!(super::threads(), 1);
    }
}
