//! Parts shared by the field works: sandbags, berms, wire, pickets,
//! blast-barrier cubes, dragon's teeth, hedgehogs and camouflage nets.
//! Everything is in the caller's kit frame (z = 0 is the ground).

use super::ids;
use crate::generators::kit::{ids as sid, Kit};
use bevy::math::{Mat4, Quat, Vec2, Vec3};
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use std::f32::consts::TAU;

/// One sandbag's length, depth and course height.
pub const BAG: Vec3 = Vec3::new(0.55, 0.32, 0.15);

/// A pillow-shaped bag centred at `c`, long side along `yaw`.
pub fn bag(k: &mut Kit, c: Vec3, yaw: f32) {
    let (l, w) = (BAG.x * 0.5, BAG.y * 0.5);
    let e = 0.06;
    let pts = [Vec2::new(-l + e, -w), Vec2::new(l - e, -w), Vec2::new(l, -w + e), Vec2::new(l, w - e), Vec2::new(l - e, w), Vec2::new(-l + e, w), Vec2::new(-l, w - e), Vec2::new(-l, -w + e)];
    k.at(Mat4::from_translation(c) * Mat4::from_rotation_z(yaw), |k| {
        k.mat(ids::CANVAS).prism(&pts, -BAG.z * 0.5, BAG.z, true, false);
    });
}

/// A sandbag wall from `a` to `b`, `courses` high from `z0`, two bags
/// deep when `thick`. Courses are staggered by half a bag.
pub fn bag_line(k: &mut Kit, a: Vec2, b: Vec2, z0: f32, courses: u32, thick: bool, r: &mut ChaCha8Rng) {
    let d = b - a;
    let len = d.length();
    if len < 0.1 {
        return;
    }
    let (dir, side) = (d / len, d.perp() / len);
    let yaw = dir.y.atan2(dir.x);
    let rows: &[f32] = if thick { &[-0.5, 0.5] } else { &[0.0] };
    for c in 0..courses {
        let off = if c % 2 == 0 { 0.0 } else { BAG.x * 0.5 };
        let n = ((len - off) / BAG.x).floor().max(1.0) as usize;
        for i in 0..n {
            for &row in rows {
                let t = off + BAG.x * (i as f32 + 0.5);
                let p = a + dir * t + side * row * BAG.y;
                let z = z0 + BAG.z * (c as f32 + 0.5);
                bag(k, p.extend(z), yaw + r.gen_range(-0.06..0.06));
            }
        }
    }
}

/// A ring of sandbags round `c` (radius to the bag centres), `courses`
/// high, leaving a gap of `gap` radians centred on angle `at` (0 = +X).
pub fn bag_ring(k: &mut Kit, c: Vec2, radius: f32, z0: f32, courses: u32, gap: Option<(f32, f32)>, r: &mut ChaCha8Rng) {
    let n = ((TAU * radius / BAG.x).round() as usize).max(6);
    for course in 0..courses {
        let off = if course % 2 == 0 { 0.0 } else { 0.5 };
        for i in 0..n {
            let a = TAU * (i as f32 + off) / n as f32;
            if let Some((at, w)) = gap {
                let da = (a - at + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
                if da.abs() < w * 0.5 {
                    continue;
                }
            }
            let p = c + Vec2::new(a.cos(), a.sin()) * radius;
            bag(k, p.extend(z0 + BAG.z * (course as f32 + 0.5)), a + TAU * 0.25 + r.gen_range(-0.05..0.05));
        }
    }
}

/// A straight earth bank from `a` to `b`: `w` wide at the foot, `h` high,
/// with a flat crest a third as wide.
pub fn berm(k: &mut Kit, a: Vec2, b: Vec2, w: f32, h: f32) {
    let d = (b - a).normalize_or_zero();
    let s = d.perp();
    let (f, t) = (s * w * 0.5, s * w * 0.17);
    let p = [a - f, b - f, b + f, a + f];
    let q = [a - t, b - t, b + t, a + t].map(|v| v.extend(h));
    let p = p.map(|v| v.extend(0.0));
    k.mat(ids::EARTH);
    k.quad(p[0], p[1], q[1], q[0]);
    k.quad(p[2], p[3], q[3], q[2]);
    k.quad(q[0], q[1], q[2], q[3]);
    k.quad(p[1], p[2], q[2], q[1]);
    k.quad(p[3], p[0], q[0], q[3]);
}

/// An earth bank in a ring round `c` from radius `r0` to `r1`, `h` high,
/// open over `gap` (angle centre, width in radians) if given.
pub fn berm_ring(k: &mut Kit, c: Vec2, r0: f32, r1: f32, h: f32, gap: Option<(f32, f32)>) {
    let n = 20;
    let (from, span) = gap.map_or((0.0, TAU), |(at, w)| (at + w * 0.5, TAU - w));
    let ring = |r: f32, z: f32, a: f32| (c + Vec2::new(a.cos(), a.sin()) * r).extend(z);
    let (m0, m1) = (r0 + (r1 - r0) * 0.35, r0 + (r1 - r0) * 0.6);
    k.mat(ids::EARTH);
    for i in 0..n {
        let (a, b) = (from + span * i as f32 / n as f32, from + span * (i + 1) as f32 / n as f32);
        k.quad(ring(r0, 0.0, b), ring(r0, 0.0, a), ring(m0, h, a), ring(m0, h, b));
        k.quad(ring(m0, h, b), ring(m0, h, a), ring(m1, h, a), ring(m1, h, b));
        k.quad(ring(m1, h, b), ring(m1, h, a), ring(r1, 0.0, a), ring(r1, 0.0, b));
    }
    if gap.is_some() {
        for a in [from, from + span] {
            let s = if a == from { 1.0 } else { -1.0 };
            let (p0, p1, p2, p3) = (ring(r0, 0.0, a), ring(m0, h, a), ring(m1, h, a), ring(r1, 0.0, a));
            if s > 0.0 { k.poly(&[p0, p1, p2, p3]) } else { k.poly(&[p3, p2, p1, p0]) };
        }
    }
}

/// A concertina razor-wire coil from `a` to `b`, radius `r`, axis at
/// height `z`. Thick wire so it reads at sprite size.
pub fn coil(k: &mut Kit, a: Vec2, b: Vec2, r: f32, z: f32) {
    let d = b - a;
    let len = d.length();
    if len < 0.1 {
        return;
    }
    let (dir, side) = (d / len, d.perp() / len);
    let loops = (len / 0.4).ceil() as usize;
    let seg = 10;
    let pt = |t: f32| {
        let ang = t * TAU;
        let along = len * t / loops as f32 + ang.sin() * 0.12;
        (a + dir * along + side * ang.cos() * r).extend(z + ang.sin() * r)
    };
    k.mat(ids::SCAFFOLD);
    for i in 0..loops * seg {
        let (t0, t1) = (i as f32 / seg as f32, (i + 1) as f32 / seg as f32);
        k.beam(pt(t0), pt(t1), 0.045, 0.045);
    }
}

/// A steel screw picket `h` high at `at`, with an eye at the top.
pub fn picket(k: &mut Kit, at: Vec2, h: f32) {
    k.mat(sid::IRON).block((at - Vec2::splat(0.035)).extend(0.0), (at + Vec2::splat(0.035)).extend(h));
    k.mat(sid::IRON).block((at - Vec2::new(0.09, 0.02)).extend(h - 0.08), (at + Vec2::new(0.09, 0.02)).extend(h));
}

/// A blast-barrier cube (fabric on a wire-mesh cage, filled with earth)
/// from `min` to `max`.
pub fn barrier_cube(k: &mut Kit, min: Vec3, max: Vec3) {
    k.mat(ids::CANVAS).block(min, max);
    k.mat(ids::EARTH).block(Vec3::new(min.x + 0.06, min.y + 0.06, max.z), Vec3::new(max.x - 0.06, max.y - 0.06, max.z + 0.03));
    // Mesh cage: corner posts and mid rails, just proud of the fabric.
    let e = 0.03;
    k.mat(sid::IRON);
    for (x, y) in [(min.x, min.y), (max.x, min.y), (max.x, max.y), (min.x, max.y)] {
        k.block(Vec3::new(x - e, y - e, min.z), Vec3::new(x + e, y + e, max.z + 0.02));
    }
    for z in [min.z + (max.z - min.z) * 0.5, max.z] {
        k.block(Vec3::new(min.x - e, min.y - e, z - e), Vec3::new(max.x + e, min.y + e, z + e));
        k.block(Vec3::new(min.x - e, max.y - e, z - e), Vec3::new(max.x + e, max.y + e, z + e));
    }
}

/// A concrete dragon's tooth (truncated pyramid) at `c`, base `s` wide.
pub fn tooth(k: &mut Kit, c: Vec2, s: f32, yaw: f32) {
    k.at(Mat4::from_translation(c.extend(0.0)) * Mat4::from_rotation_z(yaw + std::f32::consts::FRAC_PI_4), |k| {
        k.mat(ids::CONCRETE).frustum(Vec3::ZERO, s * 0.7, s * 0.22, s * 0.95, 4, true);
    });
}

/// A steel hedgehog (three crossed angle beams) at `c`, `s` across.
pub fn hedgehog(k: &mut Kit, c: Vec2, s: f32, yaw: f32) {
    let mid = c.extend(s * 0.42);
    let rot = Quat::from_rotation_z(yaw);
    k.mat(sid::IRON);
    for d in [Vec3::new(1.0, 1.0, 1.0), Vec3::new(-1.0, 1.0, -1.0), Vec3::new(1.0, -1.0, -1.0)] {
        let d = rot * d.normalize() * s * 0.55;
        k.beam(mid - d, mid + d, 0.12, 0.12);
    }
}

/// A camouflage net on four poles over `min..max`, `h` high, sagging
/// between the poles.
pub fn net(k: &mut Kit, min: Vec2, max: Vec2, h: f32, r: &mut ChaCha8Rng) {
    for p in [min, Vec2::new(max.x, min.y), max, Vec2::new(min.x, max.y)] {
        k.mat(ids::PLANKS).block((p - Vec2::splat(0.05)).extend(0.0), (p + Vec2::splat(0.05)).extend(h));
    }
    let (nx, ny) = (6, 6);
    let pt = |i: usize, j: usize, jit: f32| {
        let (u, v) = (i as f32 / nx as f32, j as f32 / ny as f32);
        let sag = (u * std::f32::consts::PI).sin() * (v * std::f32::consts::PI).sin() * 0.5;
        Vec3::new(min.x + (max.x - min.x) * u, min.y + (max.y - min.y) * v, h - sag + jit)
    };
    let jit: Vec<f32> = (0..(nx + 1) * (ny + 1)).map(|_| r.gen_range(-0.06..0.06)).collect();
    let at = |i: usize, j: usize| pt(i, j, if i == 0 || j == 0 || i == nx || j == ny { 0.0 } else { jit[j * (nx + 1) + i] });
    for j in 0..ny {
        for i in 0..nx {
            k.mat(if (i + j) % 3 == 0 { ids::PAINT } else { ids::PAINT_DARK });
            k.quad(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
        }
    }
}
