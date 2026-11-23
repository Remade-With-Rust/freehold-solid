//! Rasteriser gate for the tiny-skia -> rusty_raster move (Freehold Solid round).
//!
//! `raster_gate hash` renders every master icon at five sizes, light and dark, in every colour-vision
//! mode, with the icon's own accent, and prints one FNV-1a hash of the premultiplied RGBA bytes per
//! render. Run it on a build with each rasteriser and diff the output.
//!
//! `raster_gate time <secs>` renders every master icon at 24 and 64 px (light, no simulation) in a loop
//! for about `secs` seconds and prints the minimum frame time in ms (in-process `Instant`). The
//! workspace forbids `unsafe`, so the runner pins the process and reads the affinity back.

use solidcraft_ui_egui::icon_svg::{self, Look};
use solidcraft_ui_egui::theme::ColorVision;
use std::process::ExitCode;
use std::time::Instant;

const SIZES: [u32; 5] = [16, 24, 32, 64, 128];
const VISIONS: [(&str, ColorVision); 4] =
    [("off", ColorVision::Off), ("protan", ColorVision::Protan), ("deutan", ColorVision::Deutan), ("tritan", ColorVision::Tritan)];

fn fnv(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Every master id: the SVG file names build.rs compiles in (`icon_svg::master_ids` is test-only).
fn master_ids() -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/icons/ui/design/svg");
    let mut ids: Vec<String> = ["model", "flat", "workspace"]
        .iter()
        .filter_map(|fam| std::fs::read_dir(root.join(fam)).ok())
        .flat_map(|d| d.filter_map(Result::ok))
        .filter_map(|e| {
            let p = e.path();
            (p.extension().and_then(|x| x.to_str()) == Some("svg")).then(|| p.file_stem().map(|s| s.to_string_lossy().into_owned())).flatten()
        })
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ids = master_ids();
    match args.first().map(String::as_str) {
        Some("hash") => {
            for id in &ids {
                let accent = icon_svg::resolve(id).accent;
                for px in SIZES {
                    let Some(doc) = icon_svg::doc_for(id, px) else {
                        println!("{id}\t{px}\t-\t-\tNO-DOC");
                        continue;
                    };
                    for dark in [false, true] {
                        for (vn, vision) in VISIONS {
                            let look = Look::themed(dark, accent, vision);
                            match icon_svg::render(doc, look, px) {
                                Some(p) => println!("{id}\t{px}\t{}\t{vn}\t{:016x}", if dark { "dark" } else { "light" }, fnv(p.data())),
                                None => println!("{id}\t{px}\t{}\t{vn}\tNONE", if dark { "dark" } else { "light" }),
                            }
                        }
                    }
                }
            }
        }
        Some("each") => {
            // Per icon at 64 px (light, no simulation): the minimum render time over `reps`.
            let reps: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(200);
            for id in &ids {
                let accent = icon_svg::resolve(id).accent;
                let Some(doc) = icon_svg::doc_for(id, 64) else { continue };
                let look = Look::themed(false, accent, ColorVision::Off);
                let mut best = f64::INFINITY;
                for _ in 0..reps {
                    let t = Instant::now();
                    let ok = icon_svg::render(doc, look, 64).is_some();
                    best = best.min(t.elapsed().as_secs_f64() * 1e6);
                    if !ok {
                        break;
                    }
                }
                println!("each\t{id}\t{best:.2}");
            }
        }
        Some("time") => {
            let secs: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1.0);
            let docs: Vec<_> = ids
                .iter()
                .flat_map(|id| {
                    let accent = icon_svg::resolve(id).accent;
                    [24u32, 64].into_iter().filter_map(move |px| icon_svg::doc_for(id, px).map(|d| (d, px, accent)))
                })
                .collect();
            // The theme's palette, looked up once as the app does, outside the timed renders.
            let light = Look::themed(false, None, ColorVision::Off);
            let frame = || docs.iter().filter(|(d, px, accent)| icon_svg::render(d, Look { accent: *accent, ..light }, *px).is_some()).count();
            let n_cases = frame();
            let start = Instant::now();
            let mut best = f64::INFINITY;
            let mut n = 0u32;
            while start.elapsed().as_secs_f64() < secs || n < 3 {
                let t = Instant::now();
                let k = frame();
                best = best.min(t.elapsed().as_secs_f64() * 1e3);
                if k != n_cases {
                    println!("ERROR cases {k} != {n_cases}");
                    return ExitCode::from(5);
                }
                n += 1;
            }
            println!("time\tmin_ms\t{best:.4}\tframes\t{n}\tpages\t{n_cases}");
        }
        _ => {
            eprintln!("usage: raster_gate hash | raster_gate time <secs>");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
