use std::sync::Arc;

use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};

use super::impulse::{RoomIr, StageIr};

struct Stage {
    block: usize,
    fft_size: usize,
    active_bins: usize,
    partitions: usize,
    fft_fwd: Arc<dyn Fft<f32>>,
    fft_inv: Arc<dyn Fft<f32>>,
    scratch: Vec<Complex<f32>>,
    fft_buf: Vec<Complex<f32>>,
    prev_l: Vec<f32>,
    prev_r: Vec<f32>,
    cur_l: Vec<f32>,
    cur_r: Vec<f32>,
    out_l: Vec<f32>,
    out_r: Vec<f32>,
    fdl_l: Vec<Complex<f32>>,
    fdl_r: Vec<Complex<f32>>,
    acc_l: Vec<Complex<f32>>,
    acc_r: Vec<Complex<f32>>,
    fdl_head: usize,
    pos: usize,
}

impl Stage {
    fn new(spec: &StageIr) -> Self {
        let block = spec.block;
        let fft_size = block * 2;
        let active_bins = spec.active_bins;
        let partitions = spec.partitions.max(1);
        let mut planner = FftPlanner::<f32>::new();
        let fft_fwd = planner.plan_fft_forward(fft_size);
        let fft_inv = planner.plan_fft_inverse(fft_size);
        let scratch_len = fft_fwd
            .get_inplace_scratch_len()
            .max(fft_inv.get_inplace_scratch_len());
        Self {
            block,
            fft_size,
            active_bins,
            partitions,
            fft_fwd,
            fft_inv,
            scratch: vec![Complex::new(0.0, 0.0); scratch_len],
            fft_buf: vec![Complex::new(0.0, 0.0); fft_size],
            prev_l: vec![0.0; block],
            prev_r: vec![0.0; block],
            cur_l: vec![0.0; block],
            cur_r: vec![0.0; block],
            out_l: vec![0.0; block],
            out_r: vec![0.0; block],
            fdl_l: vec![Complex::new(0.0, 0.0); partitions * active_bins],
            fdl_r: vec![Complex::new(0.0, 0.0); partitions * active_bins],
            acc_l: vec![Complex::new(0.0, 0.0); active_bins],
            acc_r: vec![Complex::new(0.0, 0.0); active_bins],
            fdl_head: 0,
            pos: 0,
        }
    }

    #[inline]
    fn delayed(&self) -> (f32, f32) {
        (self.prev_l[self.pos], self.prev_r[self.pos])
    }

    #[inline]
    fn process(&mut self, left: f32, right: f32, ir: &StageIr) -> (f32, f32) {
        let idx = self.pos;
        self.cur_l[idx] = left;
        self.cur_r[idx] = right;
        let out = (self.out_l[idx], self.out_r[idx]);
        self.pos = idx + 1;
        if self.pos == self.block {
            self.process_block(ir);
            self.pos = 0;
        }
        out
    }

    fn clear(&mut self) {
        self.prev_l.fill(0.0);
        self.prev_r.fill(0.0);
        self.cur_l.fill(0.0);
        self.cur_r.fill(0.0);
        self.out_l.fill(0.0);
        self.out_r.fill(0.0);
        self.fdl_l.fill(Complex::new(0.0, 0.0));
        self.fdl_r.fill(Complex::new(0.0, 0.0));
        self.fdl_head = 0;
        self.pos = 0;
    }

    fn process_block(&mut self, ir: &StageIr) {
        let block = self.block;
        let fft_size = self.fft_size;
        let bins = self.active_bins;

        for i in 0..block {
            self.fft_buf[i] = Complex::new(self.prev_l[i], self.prev_r[i]);
            self.fft_buf[block + i] = Complex::new(self.cur_l[i], self.cur_r[i]);
        }
        self.prev_l.copy_from_slice(&self.cur_l);
        self.prev_r.copy_from_slice(&self.cur_r);

        self.fft_fwd
            .process_with_scratch(&mut self.fft_buf, &mut self.scratch);

        let head_off = self.fdl_head * bins;
        let slot_l = &mut self.fdl_l[head_off..head_off + bins];
        let slot_r = &mut self.fdl_r[head_off..head_off + bins];

        let dc = self.fft_buf[0];
        slot_l[0] = Complex::new(dc.re, 0.0);
        slot_r[0] = Complex::new(dc.im, 0.0);
        let inner_end = bins.min(block);
        for k in 1..inner_end {
            let a = self.fft_buf[k];
            let b = self.fft_buf[fft_size - k].conj();
            slot_l[k] = Complex::new(0.5 * (a.re + b.re), 0.5 * (a.im + b.im));
            slot_r[k] = Complex::new(0.5 * (a.im - b.im), 0.5 * (b.re - a.re));
        }
        if bins > block {
            let nyq = self.fft_buf[block];
            slot_l[block] = Complex::new(nyq.re, 0.0);
            slot_r[block] = Complex::new(nyq.im, 0.0);
        }

        self.acc_l.fill(Complex::new(0.0, 0.0));
        self.acc_r.fill(Complex::new(0.0, 0.0));

        let partitions = self.partitions;
        let mut slot = self.fdl_head;
        for part in 0..partitions {
            let fdl_off = slot * bins;
            let ir_off = part * bins;
            accumulate(
                &mut self.acc_l,
                &self.fdl_l[fdl_off..fdl_off + bins],
                &ir.left[ir_off..ir_off + bins],
            );
            accumulate(
                &mut self.acc_r,
                &self.fdl_r[fdl_off..fdl_off + bins],
                &ir.right[ir_off..ir_off + bins],
            );
            slot = if slot == 0 { partitions - 1 } else { slot - 1 };
        }

        if bins <= block {
            self.fft_buf.fill(Complex::new(0.0, 0.0));
        }
        self.fft_buf[0] = Complex::new(self.acc_l[0].re, self.acc_r[0].re);
        for k in 1..inner_end {
            let yl = self.acc_l[k];
            let yr = self.acc_r[k];
            self.fft_buf[k] = Complex::new(yl.re - yr.im, yl.im + yr.re);
            self.fft_buf[fft_size - k] = Complex::new(yl.re + yr.im, yr.re - yl.im);
        }
        if bins > block {
            self.fft_buf[block] = Complex::new(self.acc_l[block].re, self.acc_r[block].re);
        }

        self.fft_inv
            .process_with_scratch(&mut self.fft_buf, &mut self.scratch);

        for i in 0..block {
            let sample = self.fft_buf[block + i];
            self.out_l[i] = sample.re;
            self.out_r[i] = sample.im;
        }

        self.fdl_head = (self.fdl_head + 1) % partitions;
    }
}

pub struct Convolver {
    ir: Arc<RoomIr>,
    head: Stage,
    mid: Option<Stage>,
    tail: Option<Stage>,
}

impl Convolver {
    pub fn new(ir: Arc<RoomIr>) -> Self {
        let head = Stage::new(&ir.head);
        let mid = ir.mid.as_ref().map(Stage::new);
        let tail = ir.tail.as_ref().map(Stage::new);
        Self {
            ir,
            head,
            mid,
            tail,
        }
    }

    pub fn bucket(&self) -> u32 {
        self.ir.bucket
    }

    #[inline]
    pub fn process(&mut self, left: f32, right: f32) -> (f32, f32) {
        let (del_l, del_r) = self.head.delayed();
        let (mut out_l, mut out_r) = self.head.process(left, right, &self.ir.head);
        if let (Some(stage), Some(spec)) = (self.mid.as_mut(), self.ir.mid.as_ref()) {
            let (ml, mr) = stage.process(del_l, del_r, spec);
            out_l += ml;
            out_r += mr;
        }
        if let (Some(stage), Some(spec)) = (self.tail.as_mut(), self.ir.tail.as_ref()) {
            let (tl, tr) = stage.process(del_l, del_r, spec);
            out_l += tl;
            out_r += tr;
        }
        (out_l, out_r)
    }

    pub fn clear(&mut self) {
        self.head.clear();
        if let Some(mid) = self.mid.as_mut() {
            mid.clear();
        }
        if let Some(tail) = self.tail.as_mut() {
            tail.clear();
        }
    }
}

#[inline]
fn accumulate(acc: &mut [Complex<f32>], input: &[Complex<f32>], ir: &[Complex<f32>]) {
    let mut k = 0;
    let chunks = acc.len() & !3;
    while k < chunks {
        let x0 = input[k];
        let h0 = ir[k];
        acc[k].re += x0.re * h0.re - x0.im * h0.im;
        acc[k].im += x0.re * h0.im + x0.im * h0.re;
        let x1 = input[k + 1];
        let h1 = ir[k + 1];
        acc[k + 1].re += x1.re * h1.re - x1.im * h1.im;
        acc[k + 1].im += x1.re * h1.im + x1.im * h1.re;
        let x2 = input[k + 2];
        let h2 = ir[k + 2];
        acc[k + 2].re += x2.re * h2.re - x2.im * h2.im;
        acc[k + 2].im += x2.re * h2.im + x2.im * h2.re;
        let x3 = input[k + 3];
        let h3 = ir[k + 3];
        acc[k + 3].re += x3.re * h3.re - x3.im * h3.im;
        acc[k + 3].im += x3.re * h3.im + x3.im * h3.re;
        k += 4;
    }
    while k < acc.len() {
        let x = input[k];
        let h = ir[k];
        acc[k].re += x.re * h.re - x.im * h.im;
        acc[k].im += x.re * h.im + x.im * h.re;
        k += 1;
    }
}
