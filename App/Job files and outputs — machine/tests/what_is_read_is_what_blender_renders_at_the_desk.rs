//! **What the reading says a file will render, against what Blender then
//! renders — proved with a real Blender, kept in the tree and ignored.** Run by
//! hand at the desk:
//!
//! ```text
//! SMOOZY_DESK_BLENDER=<Blender> SMOOZY_DESK_VERSION=5.3 cargo test -p smoozy-job-files-machine --test what_is_read_is_what_blender_renders_at_the_desk -- --ignored --nocapture
//! ```
//!
//! **What it proves**, for every `.blend` under `SMOOZY_DESK_FILES` (by default
//! the made driver files of that version in the project's `Local archive`): the
//! file is read as *Read the file* reads it, then rendered whole by Blender's own
//! `-a`, at two hundredths of its size and otherwise as it stands. What Blender's
//! own log says it did is compared with the reading:
//!
//! - **the frames it rendered** with the frames the reading names;
//! - **the view layers, in order, at each frame**;
//! - **the location of each frame it saved**;
//! - **the samples of each view layer** at the frame the reading ends on, which is
//!   where the reading takes its one count.
//!
//! Where a file's samples change along the way, the count at each frame is
//! printed: the reading holds one.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use smoozy_job_files_machine::reading::{
    RecordedLocation, TheInvocation, TheVersionInHand, THE_CLOSING_SENTINEL, THE_OPENING_SENTINEL,
};
use smoozy_job_files_machine::reading_script::the_pre_load_reading_script;

/// One Blender run, its settings folders kept in `work`. Everything it said.
fn run(blender: &str, work: &Path, arguments: &[&str]) -> String {
    let ran = Command::new(blender)
        .args(arguments)
        .env("BLENDER_USER_CONFIG", work.join("blender/config"))
        .env("BLENDER_USER_SCRIPTS", work.join("blender/scripts"))
        .env("BLENDER_USER_EXTENSIONS", work.join("blender/ext"))
        .env("BLENDER_USER_DATAFILES", work.join("blender/datafiles"))
        .output()
        .expect("Blender starts");
    String::from_utf8_lossy(&ran.stdout).into_owned()
}

/// What Blender's log says one frame did.
#[derive(Debug, Default, Clone, PartialEq)]
struct AFrame {
    layers: Vec<(String, Option<i64>)>,
    saved: Vec<String>,
}

/// Blender's log read frame by frame: `Start rendering: <scene>, <layer>`, the
/// total in `Fra: <n> | … | Sample <at>/<of>`, and `Saved: '<location>'`.
fn what_the_log_says(said: &str) -> BTreeMap<i64, AFrame> {
    let mut frames: BTreeMap<i64, AFrame> = BTreeMap::new();
    let mut at = None;
    for line in said.lines() {
        if let Some((_, named)) = line.split_once("| Rendering frame ") {
            at = named.trim().parse::<i64>().ok();
        }
        let Some(frame) = at else { continue };
        let entry = frames.entry(frame).or_default();
        if let Some((_, named)) = line.split_once("| Start rendering: ") {
            let layer = named.split_once(", ").map_or(named, |(_, layer)| layer);
            entry.layers.push((layer.trim().to_string(), None));
        } else if let Some((_, sample)) = line.split_once("| Sample ") {
            let of = sample.split_whitespace().next().and_then(|one| one.split_once('/')).and_then(|(_, of)| of.parse().ok());
            if let (Some(of), Some(last)) = (of, entry.layers.last_mut()) {
                last.1 = Some(of);
            }
        } else if let Some((_, named)) = line.split_once("| Saved: '") {
            entry.saved.push(named.trim_end().trim_end_matches('\'').to_string());
        }
    }
    frames
}

fn as_text(bytes: &serde_json::Value) -> String {
    let bytes: Vec<u8> = bytes
        .as_array()
        .map(|all| all.iter().map(|one| one.as_u64().unwrap_or(0) as u8).collect())
        .unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
#[ignore = "run by hand at the desk with a real Blender"]
fn every_file_renders_the_frames_layers_names_and_samples_the_reading_gave() {
    let blender = std::env::var("SMOOZY_DESK_BLENDER").expect("SMOOZY_DESK_BLENDER");
    let version = std::env::var("SMOOZY_DESK_VERSION").expect("SMOOZY_DESK_VERSION");
    let (major, minor) = version.split_once('.').expect("a version, as 5.3");
    let (major, minor): (u16, u16) = (major.parse().expect("a number"), minor.parse().expect("a number"));
    let folder = std::env::var("SMOOZY_DESK_FILES").map(PathBuf::from).unwrap_or_else(|_| {
        PathBuf::from(format!("{}/../../Local archive/Smoozy driver test files/Made/{version}", env!("CARGO_MANIFEST_DIR")))
    });
    let work = std::env::temp_dir().join(format!("smoozy-read-and-rendered-{}", std::process::id()));
    std::fs::create_dir_all(&work).expect("a folder");
    let work = work.canonicalize().expect("its own location");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
        .unwrap_or_else(|why| panic!("{}: {why}", folder.display()))
        .filter_map(|one| one.ok().map(|one| one.path()))
        .filter(|one| one.extension().is_some_and(|ending| ending == "blend"))
        .collect();
    files.sort();
    if let Ok(only) = std::env::var("SMOOZY_DESK_ONLY") {
        files.retain(|one| one.to_string_lossy().contains(&only));
    }
    assert!(!files.is_empty(), "no files in {}", folder.display());

    let mut wrong = Vec::new();
    for (number, original) in files.iter().enumerate() {
        let here = work.join(number.to_string());
        std::fs::create_dir_all(&here).expect("a folder");
        let file = here.join("scene.blend");
        std::fs::copy(original, &file).expect("a copy");
        let named = original.file_stem().expect("a name").to_string_lossy().into_owned();
        let script = the_pre_load_reading_script(&TheInvocation {
            the_blender_build_path: blender.clone(),
            the_blend_path_on_the_machine: RecordedLocation::of(file.to_str().expect("text").as_bytes().to_vec()),
            the_version_it_will_render_by: TheVersionInHand::of(major, minor),
            the_frames_the_job_covers: Vec::new(),
            the_check_is_written_as_a_picture: false,
            the_check_is_marked: false,
        })
        .expect("composed");
        let reading = here.join("reading.py");
        std::fs::write(&reading, script).expect("written");
        let said = run(&blender, &work, &[
            "--factory-startup", "--background", "--enable-autoexec", "--python-exit-code", "63",
            file.to_str().expect("text"), "--python", reading.to_str().expect("text"),
        ]);
        let (opening, closing) = (String::from_utf8_lossy(THE_OPENING_SENTINEL), String::from_utf8_lossy(THE_CLOSING_SENTINEL));
        let Some(document) = said.split_once(&*opening).and_then(|(_, rest)| rest.split_once(&*closing)).map(|(document, _)| document) else {
            wrong.push(format!("{named}: no reading came back"));
            continue;
        };
        let document: serde_json::Value = serde_json::from_str(document).expect("the reading is JSON");
        let scene_name = as_text(&document["the_scene_it_read"]);
        let scene = document["settings"]["scenes"].as_array().expect("scenes").iter().find(|one| one["name"] == scene_name.as_str()).expect("its scene").clone();

        let rendered = what_the_log_says(&run(&blender, &work, &[
            "--factory-startup", "--background", "--enable-autoexec", file.to_str().expect("text"),
            "--log", "render,cycles", "--log-level", "debug", "--python-expr",
            "import bpy; bpy.context.scene.render.resolution_percentage = 2", "-a",
        ]));

        let (start, end, step) = (scene["frame_start"].as_i64().unwrap(), scene["frame_end"].as_i64().unwrap(), scene["frame_step"].as_i64().unwrap());
        let its_frames: Vec<i64> = (start..=end).step_by(step as usize).collect();
        let mut here_wrong = Vec::new();
        if rendered.keys().copied().collect::<Vec<_>>() != its_frames {
            here_wrong.push(format!("frames read {its_frames:?}, rendered {:?}", rendered.keys().collect::<Vec<_>>()));
        }
        let per_frame: BTreeMap<i64, &serde_json::Value> = document["outputs"]["per_frame"].as_array().expect("frames").iter().map(|one| (one["frame"].as_i64().unwrap(), one)).collect();
        let cycles = scene["engine_as_read"] == "CYCLES";
        let mut counts = Vec::new();
        for (frame, did) in &rendered {
            let Some(read) = per_frame.get(frame) else { continue };
            let layers: Vec<String> = read["view_layers_that_render"].as_array().expect("layers").iter().map(as_text).collect();
            let its_layers: Vec<String> = did.layers.iter().map(|one| one.0.clone()).collect();
            if layers != its_layers {
                here_wrong.push(format!("frame {frame}: layers read {layers:?}, rendered {its_layers:?}"));
            }
            let answered = as_text(&read["the_regular_output_paths_answered_path"]);
            if did.saved != [answered.clone()] {
                here_wrong.push(format!("frame {frame}: name read {answered}, saved {:?}", did.saved));
            }
            counts.push((*frame, did.layers.iter().map(|one| one.1).collect::<Vec<_>>()));
        }
        // The count the reading took, for each layer that rendered at the last frame.
        let the_scenes = scene["sample_counts"][if cycles { "cycles" } else { "eevee" }].as_i64().expect("a count");
        if let Some(did) = rendered.values().last() {
            for (layer, count) in &did.layers {
                let own = scene["view_layers"].as_array().expect("layers").iter().find(|one| one["name"] == layer.as_str()).and_then(|one| one["own_sample_count"].as_i64()).unwrap_or(0);
                let read = if own > 0 && scene["layer_samples_rule"] == "Use" { own } else { the_scenes };
                if cycles && *count != Some(read) {
                    here_wrong.push(format!("{layer}: samples read {read}, rendered {count:?}"));
                }
            }
        }
        let changing = counts.windows(2).any(|two| two[0].1 != two[1].1);
        println!(
            "{named}: {}{}",
            if here_wrong.is_empty() { "the same" } else { "DIFFERS" },
            if changing { format!("; read {the_scenes} samples, rendered {counts:?}") } else { String::new() }
        );
        for one in here_wrong {
            println!("    {one}");
            wrong.push(format!("{named}: {one}"));
        }
    }
    assert!(wrong.is_empty(), "the reading and the render differ: {wrong:#?}");
}
