// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Software renderer for pictures of the window (studio#013). Draws the
//! triangles of egui on the CPU: no GPU, same bytes on every machine with
//! the same binary. Used by `examples/screenshots.rs` for `docs/img`.
//!
//! Like the egui wgpu shader: colours premultiplied, blended in gamma space,
//! textures sampled bilinear with clamped edges.

use std::collections::HashMap;

use eframe::egui::{self, Color32, ColorImage, TextureId, TexturesDelta, epaint::ImageData};

/// Textures of the egui context, kept from the deltas of every frame.
#[derive(Default)]
pub struct SoftwareRenderer {
    textures: HashMap<TextureId, ColorImage>,
}

impl SoftwareRenderer {
    /// Applies new and freed textures of one frame.
    pub fn update(&mut self, delta: &TexturesDelta) {
        // Each texture on its own: the order between textures does not matter.
        #[expect(clippy::iter_over_hash_type)]
        for (id, deltas) in &delta.set {
            for image_delta in deltas {
                self.apply(*id, image_delta);
            }
        }
        #[expect(clippy::iter_over_hash_type)]
        for id in &delta.free {
            self.textures.remove(id);
        }
    }

    fn apply(&mut self, id: TextureId, image_delta: &egui::epaint::ImageDelta) {
        let ImageData::Color(patch) = &image_delta.image;
        let Some([x0, y0]) = image_delta.pos else {
            self.textures.insert(id, (**patch).clone());
            return;
        };
        let Some(texture) = self.textures.get_mut(&id) else {
            return;
        };
        let [w, h] = patch.size;
        for y in 0..h {
            for x in 0..w {
                let (tx, ty) = (x0 + x, y0 + y);
                if tx < texture.size[0] && ty < texture.size[1] {
                    texture.pixels[ty * texture.size[0] + tx] = patch.pixels[y * w + x];
                }
            }
        }
    }

    /// Number of textures kept.
    pub fn texture_count(&self) -> usize {
        self.textures.len()
    }

    /// Picture of `primitives` (from `Context::tessellate`), `size` in
    /// pixels, on an opaque `background`. Paint callbacks are skipped.
    pub fn render(
        &self,
        primitives: &[egui::ClippedPrimitive],
        size: [usize; 2],
        pixels_per_point: f32,
        background: Color32,
    ) -> ColorImage {
        let [width, height] = size;
        let mut target = vec![rgba(background); width * height];
        for primitive in primitives {
            let egui::epaint::Primitive::Mesh(mesh) = &primitive.primitive else {
                continue;
            };
            let clip = primitive.clip_rect * pixels_per_point;
            let clip = [
                clamp_px(clip.min.x, width),
                clamp_px(clip.min.y, height),
                clamp_px(clip.max.x, width),
                clamp_px(clip.max.y, height),
            ];
            let texture = self.textures.get(&mesh.texture_id);
            for tri in mesh.indices.as_chunks::<3>().0 {
                let corners = tri.map(|i| mesh.vertices.get(i as usize));
                let [Some(a), Some(b), Some(c)] = corners else {
                    continue;
                };
                draw_triangle(
                    &mut target,
                    width,
                    clip,
                    [a, b, c],
                    pixels_per_point,
                    texture,
                );
            }
        }
        let pixels = target
            .into_iter()
            .map(|[r, g, b, _]| Color32::from_rgb(to_u8(r), to_u8(g), to_u8(b)))
            .collect();
        ColorImage::new(size, pixels)
    }
}

/// RGBA bytes of `image`, rows from the top.
pub fn image_bytes(image: &ColorImage) -> Vec<u8> {
    image.pixels.iter().flat_map(|c| c.to_array()).collect()
}

/// `value` rounded to a pixel index in `0..=max`.
pub(crate) fn clamp_px(value: f32, max: usize) -> usize {
    (value.round().max(0.0) as usize).min(max)
}

fn rgba(color: Color32) -> [f32; 4] {
    color.to_array().map(|v| f32::from(v) / 255.0)
}

fn to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Twice the signed area of `a b p`.
fn edge(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// A pixel centre exactly on an edge belongs to one of the two triangles
/// sharing it: shared edges run in opposite directions. No double blend.
fn owns_edge(a: [f32; 2], b: [f32; 2]) -> bool {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    dy > 0.0 || (dy == 0.0 && dx > 0.0)
}

fn draw_triangle(
    target: &mut [[f32; 4]],
    width: usize,
    clip: [usize; 4],
    vertices: [&egui::epaint::Vertex; 3],
    pixels_per_point: f32,
    texture: Option<&ColorImage>,
) {
    let mut v = vertices;
    let mut p = v.map(|v| [v.pos.x * pixels_per_point, v.pos.y * pixels_per_point]);
    let mut area = edge(p[0], p[1], p[2]);
    if area == 0.0 {
        return;
    }
    // egui mixes winding orders: make all triangles turn the same way.
    if area < 0.0 {
        v.swap(1, 2);
        p.swap(1, 2);
        area = -area;
    }
    let min_x = p.iter().map(|q| q[0]).fold(f32::INFINITY, f32::min);
    let max_x = p.iter().map(|q| q[0]).fold(f32::NEG_INFINITY, f32::max);
    let min_y = p.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min);
    let max_y = p.iter().map(|q| q[1]).fold(f32::NEG_INFINITY, f32::max);
    let x0 = clip[0].max(clamp_px(min_x.floor(), width));
    let x1 = clip[2].min(clamp_px(max_x.ceil(), width));
    let height = target.len() / width.max(1);
    let y0 = clip[1].max(clamp_px(min_y.floor(), height));
    let y1 = clip[3].min(clamp_px(max_y.ceil(), height));
    let colors = v.map(|v| rgba(v.color));
    let uvs = v.map(|v| [v.uv.x, v.uv.y]);
    let edges = [(1, 2), (2, 0), (0, 1)];
    for y in y0..y1 {
        for x in x0..x1 {
            let centre = [x as f32 + 0.5, y as f32 + 0.5];
            let mut w = [0.0_f32; 3];
            let mut inside = true;
            for (k, (i, j)) in edges.into_iter().enumerate() {
                let e = edge(p[i], p[j], centre);
                if e < 0.0 || (e == 0.0 && !owns_edge(p[i], p[j])) {
                    inside = false;
                    break;
                }
                w[k] = e / area;
            }
            if !inside {
                continue;
            }
            let mix = |values: [[f32; 4]; 3], n: usize| {
                w[0] * values[0][n] + w[1] * values[1][n] + w[2] * values[2][n]
            };
            let mut src = [0.0_f32; 4];
            for (n, value) in src.iter_mut().enumerate() {
                *value = mix(colors, n);
            }
            if let Some(texture) = texture {
                let u = w[0] * uvs[0][0] + w[1] * uvs[1][0] + w[2] * uvs[2][0];
                let t = w[0] * uvs[0][1] + w[1] * uvs[1][1] + w[2] * uvs[2][1];
                let texel = sample(texture, u, t);
                for (value, tex) in src.iter_mut().zip(texel) {
                    *value *= tex;
                }
            }
            let dst = &mut target[y * width + x];
            let keep = 1.0 - src[3];
            for (d, s) in dst.iter_mut().zip(src) {
                *d = s + *d * keep;
            }
        }
    }
}

/// Bilinear sample at `u`, `v` (0..1), edges clamped.
fn sample(texture: &ColorImage, u: f32, v: f32) -> [f32; 4] {
    let [w, h] = texture.size;
    if w == 0 || h == 0 {
        return [1.0; 4];
    }
    let fx = (u * w as f32 - 0.5).clamp(0.0, (w - 1) as f32);
    let fy = (v * h as f32 - 0.5).clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (ax, ay) = (fx - x0 as f32, fy - y0 as f32);
    let at = |x: usize, y: usize| rgba(texture.pixels[y * w + x]);
    let (c00, c10, c01, c11) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
    let mut out = [0.0; 4];
    for (n, value) in out.iter_mut().enumerate() {
        let top = c00[n] + (c10[n] - c00[n]) * ax;
        let bottom = c01[n] + (c11[n] - c01[n]) * ax;
        *value = top + (bottom - top) * ay;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, Rect, epaint::Mesh};

    fn primitive(mesh: Mesh, clip: Rect) -> egui::ClippedPrimitive {
        egui::ClippedPrimitive {
            clip_rect: clip,
            primitive: egui::epaint::Primitive::Mesh(mesh),
        }
    }

    fn full() -> Rect {
        Rect::from_min_max(Pos2::ZERO, Pos2::new(100.0, 100.0))
    }

    #[test]
    fn rect_covers_exact_pixels() {
        let mut mesh = Mesh::default();
        mesh.add_colored_rect(
            Rect::from_min_max(Pos2::new(1.0, 1.0), Pos2::new(3.0, 2.0)),
            Color32::RED,
        );
        let image = SoftwareRenderer::default().render(
            &[primitive(mesh, full())],
            [4, 3],
            1.0,
            Color32::WHITE,
        );
        let red: Vec<usize> = (0..12)
            .filter(|&i| image.pixels[i] == Color32::RED)
            .collect();
        assert_eq!(red, [5, 6]);
        assert_eq!(image.pixels[0], Color32::WHITE);
    }

    /// Half transparent quad: the diagonal shared by its two triangles is
    /// blended once, so every pixel has the same colour.
    #[test]
    fn shared_diagonal_blended_once() {
        let mut mesh = Mesh::default();
        mesh.add_colored_rect(
            Rect::from_min_max(Pos2::ZERO, Pos2::new(8.0, 8.0)),
            Color32::from_black_alpha(128),
        );
        let image = SoftwareRenderer::default().render(
            &[primitive(mesh, full())],
            [8, 8],
            1.0,
            Color32::WHITE,
        );
        let first = image.pixels[0];
        assert_ne!(first, Color32::WHITE);
        assert!(
            image.pixels.iter().all(|&p| p == first),
            "{:?}",
            image.pixels
        );
    }

    #[test]
    fn clip_rect_cuts() {
        let mut mesh = Mesh::default();
        mesh.add_colored_rect(full(), Color32::BLUE);
        let clip = Rect::from_min_max(Pos2::ZERO, Pos2::new(2.0, 1.0));
        let image = SoftwareRenderer::default().render(
            &[primitive(mesh, clip)],
            [4, 2],
            1.0,
            Color32::WHITE,
        );
        let blue = image.pixels.iter().filter(|&&p| p == Color32::BLUE).count();
        assert_eq!(blue, 2);
    }

    #[test]
    fn texture_multiplies_vertex_colour() {
        let mut renderer = SoftwareRenderer::default();
        let id = TextureId::Managed(7);
        let mut delta = TexturesDelta::default();
        delta.push(
            id,
            egui::epaint::ImageDelta::full(
                ColorImage::new([1, 1], vec![Color32::from_rgb(0, 255, 0)]),
                egui::TextureOptions::LINEAR,
            ),
        );
        renderer.update(&delta);
        assert_eq!(renderer.texture_count(), 1);
        let mut mesh = Mesh::with_texture(id);
        mesh.add_rect_with_uv(
            Rect::from_min_max(Pos2::ZERO, Pos2::new(2.0, 2.0)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::from_rgb(255, 255, 0),
        );
        let image = renderer.render(&[primitive(mesh, full())], [2, 2], 1.0, Color32::BLACK);
        assert!(
            image
                .pixels
                .iter()
                .all(|&p| p == Color32::from_rgb(0, 255, 0))
        );
        delta = TexturesDelta::default();
        delta.free(id);
        renderer.update(&delta);
        assert_eq!(renderer.texture_count(), 0);
    }

    /// Patch update writes only its region.
    #[test]
    fn patch_updates_region_only() {
        let mut renderer = SoftwareRenderer::default();
        let id = TextureId::Managed(1);
        let mut delta = TexturesDelta::default();
        delta.push(
            id,
            egui::epaint::ImageDelta::full(
                ColorImage::new([2, 1], vec![Color32::BLACK; 2]),
                egui::TextureOptions::NEAREST,
            ),
        );
        delta.push(
            id,
            egui::epaint::ImageDelta::partial(
                [1, 0],
                ColorImage::new([1, 1], vec![Color32::WHITE]),
                egui::TextureOptions::NEAREST,
            ),
        );
        renderer.update(&delta);
        assert_eq!(
            renderer.textures[&id].pixels,
            [Color32::BLACK, Color32::WHITE]
        );
    }
}
