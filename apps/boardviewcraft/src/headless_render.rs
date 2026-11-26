//! Headless PNG renderer for PCB Top and Bottom views.

use bvc_core::board::Board;
use bvc_core::model::{Point, Side};
use bvc_core::parser::registry::ParserRegistry;
use image::{Rgba, RgbaImage};
use std::path::Path;

const WIDTH: u32 = 1200;
const HEIGHT: u32 = 900;
const BG: Rgba<u8> = Rgba([0xF8, 0xFA, 0xFC, 0xFF]);
const OUTLINE_COLOR: Rgba<u8> = Rgba([0x16, 0xA3, 0x4A, 0xFF]);
const PART_COLOR: Rgba<u8> = Rgba([0x25, 0x63, 0xEB, 0xFF]);
const PIN_COLOR: Rgba<u8> = Rgba([0xD9, 0x77, 0x06, 0xFF]);
const VIA_COLOR: Rgba<u8> = Rgba([0x7C, 0x3A, 0xED, 0xFF]);

pub fn render_file_to_pngs(
    input: &Path,
    out_top: &Path,
    out_bottom: &Path,
) -> Result<(), String> {
    let bytes = std::fs::read(input).map_err(|e| format!("read {}: {e}", input.display()))?;
    let name = input
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("board.cad");
    let board = ParserRegistry::default()
        .parse_file(name, &bytes)
        .map_err(|e| format!("parse {}: {e}", input.display()))?;

    let top_img = render_side(&board, Side::Top);
    top_img
        .save(out_top)
        .map_err(|e| format!("save {}: {e}", out_top.display()))?;

    let bottom_img = render_side(&board, Side::Bottom);
    bottom_img
        .save(out_bottom)
        .map_err(|e| format!("save {}: {e}", out_bottom.display()))?;

    Ok(())
}

fn board_bounds(board: &Board) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    let mut include = |p: Point| {
        if p.x.is_finite() && p.y.is_finite() {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }
    };

    for &p in &board.outline_polygon {
        include(p);
    }
    for part in &board.parts {
        include(part.p1);
        include(part.p2);
    }
    for pin in &board.pins {
        include(pin.pos);
    }
    for via in &board.vias {
        include(via.pos);
    }

    if !min_x.is_finite() {
        return (0.0, 0.0, 100.0, 100.0);
    }
    if (max_x - min_x).abs() < 1e-6 {
        max_x = min_x + 10.0;
    }
    if (max_y - min_y).abs() < 1e-6 {
        max_y = min_y + 10.0;
    }
    (min_x, min_y, max_x, max_y)
}

fn render_side(board: &Board, side: Side) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(WIDTH, HEIGHT, BG);
    let (min_x, min_y, max_x, max_y) = board_bounds(board);

    let pad = 40.0;
    let span_x = (max_x - min_x).max(1e-6);
    let span_y = (max_y - min_y).max(1e-6);
    let scale = ((WIDTH as f64 - 2.0 * pad) / span_x).min((HEIGHT as f64 - 2.0 * pad) / span_y);

    let offset_x = (WIDTH as f64 - span_x * scale) * 0.5;
    let offset_y = (HEIGHT as f64 - span_y * scale) * 0.5;

    let to_px = |p: Point| -> (i32, i32) {
        let nx = if side == Side::Bottom {
            max_x - p.x
        } else {
            p.x - min_x
        };
        let ny = max_y - p.y;
        let x = (offset_x + nx * scale).round() as i32;
        let y = (offset_y + ny * scale).round() as i32;
        (x, y)
    };

    // Outline
    if board.outline_polygon.len() >= 2 {
        for i in 0..board.outline_polygon.len() {
            let a = to_px(board.outline_polygon[i]);
            let b = to_px(board.outline_polygon[(i + 1) % board.outline_polygon.len()]);
            draw_line(&mut img, a.0, a.1, b.0, b.1, OUTLINE_COLOR);
        }
    }

    // Parts
    for part in &board.parts {
        if part.side != side && part.side != Side::Both {
            continue;
        }
        if let Some(bbox) = part.bounding_box {
            let p1 = to_px(Point::new(bbox.min_x, bbox.min_y));
            let p2 = to_px(Point::new(bbox.max_x, bbox.max_y));
            draw_rect_outline(&mut img, p1.0.min(p2.0), p1.1.min(p2.1), p1.0.max(p2.0), p1.1.max(p2.1), PART_COLOR);
        } else {
            let outline = bvc_core::board::synthesize_part_outline(part, &board.pins);
            if outline.len() >= 2 {
                for i in 0..outline.len() {
                    let a = to_px(outline[i]);
                    let b = to_px(outline[(i + 1) % outline.len()]);
                    draw_line(&mut img, a.0, a.1, b.0, b.1, PART_COLOR);
                }
            } else {
                let p = to_px(part.p1);
                draw_rect_outline(&mut img, p.0 - 3, p.1 - 3, p.0 + 3, p.1 + 3, PART_COLOR);
            }
        }
    }

    // Vias
    for via in &board.vias {
        let p = to_px(via.pos);
        let r = ((via.radius * scale).round() as i32).clamp(1, 8);
        draw_filled_circle(&mut img, p.0, p.1, r, VIA_COLOR);
    }

    // Pins
    for pin in &board.pins {
        if pin.side != side && pin.side != Side::Both {
            continue;
        }
        let p = to_px(pin.pos);
        let r = ((pin.radius * scale).round() as i32).clamp(2, 10);
        draw_filled_circle(&mut img, p.0, p.1, r, PIN_COLOR);
    }

    img
}

fn put(img: &mut RgbaImage, x: i32, y: i32, color: Rgba<u8>) {
    if x >= 0 && y >= 0 && (x as u32) < img.width() && (y as u32) < img.height() {
        img.put_pixel(x as u32, y as u32, color);
    }
}

fn draw_line(img: &mut RgbaImage, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: Rgba<u8>) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        put(img, x0, y0, color);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn draw_rect_outline(img: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgba<u8>) {
    draw_line(img, x0, y0, x1, y0, color);
    draw_line(img, x1, y0, x1, y1, color);
    draw_line(img, x1, y1, x0, y1, color);
    draw_line(img, x0, y1, x0, y0, color);
}

fn draw_filled_circle(img: &mut RgbaImage, cx: i32, cy: i32, r: i32, color: Rgba<u8>) {
    let r2 = r * r;
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy <= r2 {
                put(img, cx + dx, cy + dy, color);
            }
        }
    }
}
