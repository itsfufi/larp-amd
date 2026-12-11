//! Measure CPU translation on a fixed set of captured shaders. Use the same
//! corpus for both builds. The example uses a fixed RDNA2 reference profile
//! and runs without a GPU. It writes the DXIL and the host bindings separately.
//!
//! Run with `cargo run --release -p larp-shader --example shader_batch --`
//! followed by one of these commands:
//!
//! - `pick created-shaders.bin corpus.bin compute 500` selects compute shaders.
//! - `pick created-shaders.bin corpus.bin mixed 500` selects two compute shaders
//!   per vertex, pixel and mesh shader. Use a positive multiple of five.
//! - `cpu corpus.bin baseline 3` writes `baseline.dxilbin` and `baseline.bindings`
//!   after three timed runs. Change the output name for the second build.
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use larp_shader::emit::{self, HostShader};
use larp_shader::{Container, FourCC};

const TAG: &[u8] = b"VICPSHD1";

fn records(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut rest = bytes
        .strip_prefix(TAG)
        .expect("not a Larp created-shaders archive");
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let (header, tail) = rest.split_at_checked(4).expect("truncated shader length");
        let size = u32::from_le_bytes(header.try_into().unwrap()) as usize;
        let (body, next) = tail.split_at_checked(size).expect("truncated shader data");
        rest = next;
        Some(body)
    })
}

fn stage(bytes: &[u8]) -> Option<&'static str> {
    let c = Container::parse(bytes).ok()?;
    // The title's DXIL part keeps the usual stage tag in its first dword,
    // but can have an Xbox-native payload rather than a PC LLVM bitstream.
    let part = c.part(FourCC::DXIL)?.data;
    let kind = u16::from_le_bytes(part.get(2..4)?.try_into().ok()?);
    match kind {
        0 => Some("Pixel"),
        1 => Some("Vertex"),
        5 => Some("Compute"),
        13 => Some("Mesh"),
        _ => None,
    }
}

fn id(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

// Seed the order without depending on archive order or measuring any corpus
// selection work. The same bytes must remain selected for baseline and candidate.
fn pick(input: &Path, output: &Path, mix: &str, count: usize) {
    assert!(count > 0, "the sample must contain at least one shader");
    let data = fs::read(input).unwrap();
    let mut stages: BTreeMap<&str, BTreeMap<String, &[u8]>> = BTreeMap::new();
    for body in records(&data) {
        if let Some(kind) = stage(body) {
            stages.entry(kind).or_default().insert(id(body), body);
        }
    }
    let quotas = if mix == "mixed" {
        assert_eq!(count % 5, 0, "mixed samples need a multiple of five");
        let part = count / 5;
        vec![
            ("Compute", part * 2),
            ("Vertex", part),
            ("Pixel", part),
            ("Mesh", part),
        ]
    } else {
        assert_eq!(mix, "compute");
        vec![("Compute", count)]
    };
    let mut selected = Vec::new();
    let mut translated = std::collections::BTreeSet::new();
    for (kind, quota) in quotas {
        let mut good = 0;
        let mut rejected = 0;
        let source = stages
            .get(kind)
            .unwrap_or_else(|| panic!("no {kind} shaders in the input archive"));
        for body in source.values() {
            let Ok(shader) = emit::translate(body) else {
                rejected += 1;
                continue;
            };
            if !translated.insert(blake3::hash(&shader.dxil).to_hex().to_string()) {
                continue;
            }
            selected.push(*body);
            good += 1;
            if good == quota {
                break;
            }
        }
        assert_eq!(good, quota, "{kind}: not enough translatable shaders");
        println!(
            "selected {good} {kind} of {}, skipped {rejected} unsupported while filling quota",
            source.len()
        );
    }
    let mut out = BufWriter::new(fs::File::create(output).unwrap());
    out.write_all(TAG).unwrap();
    for body in selected {
        out.write_all(&(body.len() as u32).to_le_bytes()).unwrap();
        out.write_all(body).unwrap();
    }
    out.flush().unwrap();
}

fn cpu(input: &[&[u8]], rounds: usize) -> Vec<HostShader> {
    let mut shaders = Vec::new();
    for round in 1..=rounds {
        shaders.clear();
        let now = Instant::now();
        for body in input {
            shaders.push(emit::translate(body).unwrap_or_else(|e| panic!("{}: {e}", id(body))));
        }
        println!(
            "cpu_ms round={round} n={} elapsed={:.4}",
            input.len(),
            now.elapsed().as_secs_f64() * 1000.
        );
    }
    shaders
}

// Output both raw bytes for cmp, and host binding metadata in a separate
// file. Hashing, file I/O and metadata formatting are outside timed spans.
fn save(base: &Path, source: &[&[u8]], shaders: Vec<HostShader>) {
    let mut out = BufWriter::new(fs::File::create(base.with_extension("dxilbin")).unwrap());
    let mut metadata = BufWriter::new(fs::File::create(base.with_extension("bindings")).unwrap());
    for (body, mut shader) in source.iter().zip(shaders) {
        let dxil = std::mem::take(&mut shader.dxil);
        out.write_all(&(dxil.len() as u64).to_le_bytes()).unwrap();
        out.write_all(&dxil).unwrap();
        writeln!(metadata, "{} {shader:?}", id(body)).unwrap();
    }
    out.flush().unwrap();
    metadata.flush().unwrap();
}

fn main() {
    // A reference profile makes measurements repeatable across machines.
    emit::set_host_amd(true);
    emit::set_host_rdna2(true);
    emit::set_host_max_wave(64);
    emit::set_view_heap_limit(999_999);
    emit::set_view_title_limit(606_782);
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, input, output, mix, n] if cmd == "pick" => {
            pick(Path::new(input), Path::new(output), mix, n.parse().unwrap())
        }
        [cmd, input, output, n] if cmd == "cpu" => {
            let data = fs::read(input).unwrap();
            let input: Vec<_> = records(&data).collect();
            assert!(!input.is_empty(), "empty corpus");
            let n = n.parse().unwrap();
            assert!(n > 0);
            let translated = cpu(&input, n);
            save(Path::new(output), &input, translated);
        }
        _ => panic!("pick INPUT CORPUS compute|mixed N | cpu CORPUS OUTPUT ROUNDS"),
    }
}
