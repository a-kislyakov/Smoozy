//! **`Render Settings` Q2 item 1, `Render Settings` C8 and `Rendering` L10, P1a — choosing a
//! camera in real Blenders**, kept in the tree and ignored. Added 2026-12-01
//! (want 2 of the product review, confirmed 2026-11-28). Run by hand at the
//! desk, one Blender at a time:
//!
//! ```text
//! SMOOZY_DESK_ONLY=53 cargo test -p smoozy-rendering-machine camera_at_the_desk -- --ignored --nocapture --test-threads=1
//! ```
//!
//! **What runs is the render worker's driver, whole**, through
//! [`super::the_5_3_readings_at_the_desk`]'s harness: the real reading, P1a's
//! name validation, the launch material and the render. Three cameras face
//! flat-shaded red, green and blue planes in Workbench; rendered BMP pixels
//! prove which camera rendered every frame, in a scene with camera-bound
//! timeline markers and in one without, and verify the `.blend` bytes are
//! unchanged before and after.
//!
//! **What this does not prove**: Linux or a graphics card. Every run is on the
//! processor, on this Mac, with files saved by a Blender with no window.

use std::path::{Path, PathBuf};

use smoozy_render_settings_machine::names::{AnchorState, ExactName, Provenance};
use smoozy_render_settings_machine::payload::{CameraEntry, SceneEntry};

use super::the_5_3_readings_at_the_desk::{make, one_job_whole, the_blenders, the_folder, WhatCameBack};
use crate::material::tests::an_untouched_payload;

/// Workbench FLAT with OBJECT colour, 32x32 BMP: three orthographic cameras
/// (`Cam_Red`, `Cam_Green`, `Cam_Blue`) facing three pure RGB planes, plus a
/// second scene `OtherScene` holding `Cam_Other`.
const THE_CAMERA_SCENE: &str = r#"
import bpy, sys
out = sys.argv[sys.argv.index("--") + 1]
bpy.ops.wm.read_factory_settings(use_empty=True)

scene = bpy.context.scene
scene.name = "Scene"
scene.render.engine = "BLENDER_WORKBENCH"
scene.display.shading.light = "FLAT"
scene.display.shading.color_type = "OBJECT"
scene.render.resolution_x = 32
scene.render.resolution_y = 32
scene.render.resolution_percentage = 100
scene.render.filepath = "//render/f_"
scene.render.image_settings.file_format = "BMP"
scene.render.image_settings.color_mode = "RGB"
scene.frame_start = 1
scene.frame_end = 3

def add_plane_and_camera(name, x, rgba):
    mesh = bpy.data.meshes.new(name + "_Mesh")
    s = 4.0
    mesh.from_pydata([(x - s, -s, 0), (x + s, -s, 0), (x + s, s, 0), (x - s, s, 0)], [], [(0, 1, 2, 3)])
    plane = bpy.data.objects.new(name + "_Plane", mesh)
    plane.color = rgba
    scene.collection.objects.link(plane)

    cam_data = bpy.data.cameras.new(name)
    cam_data.type = "ORTHO"
    cam_data.ortho_scale = 2.0
    cam = bpy.data.objects.new(name, cam_data)
    cam.location = (x, 0.0, 5.0)
    cam.rotation_euler = (0.0, 0.0, 0.0)
    scene.collection.objects.link(cam)
    return cam

cam_red = add_plane_and_camera("Cam_Red", 0.0, (1.0, 0.0, 0.0, 1.0))
cam_green = add_plane_and_camera("Cam_Green", 10.0, (0.0, 1.0, 0.0, 1.0))
cam_blue = add_plane_and_camera("Cam_Blue", 20.0, (0.0, 0.0, 1.0, 1.0))
scene.camera = cam_red

other = bpy.data.scenes.new("OtherScene")
other_cam_data = bpy.data.cameras.new("Cam_Other")
other_cam = bpy.data.objects.new("Cam_Other", other_cam_data)
other.collection.objects.link(other_cam)
other.camera = other_cam
"#;

const ADD_MARKERS: &str = r#"
for frame, cam in [(1, cam_red), (2, cam_green), (3, cam_blue)]:
    m = scene.timeline_markers.new(f"M_{frame}", frame=frame)
    m.camera = cam
"#;

fn make_camera_blend(blender: &Path, here: &Path, name: &str, with_markers: bool) -> PathBuf {
    let extra = if with_markers { ADD_MARKERS } else { "" };
    make(
        blender,
        &format!(
            "{THE_CAMERA_SCENE}\n{extra}\nscene.frame_current = 1\nprint(\"SMOOZY-DESK-CAMERA-MADE\", bpy.app.version_string, flush=True)\nbpy.ops.wm.save_as_mainfile(filepath=out)\n"
        ),
        here,
        name,
    )
}

/// Center pixel `(r, g, b)` of a 24-bit uncompressed RGB BMP.
fn center_rgb(path: &Path) -> (u8, u8, u8) {
    let raw = std::fs::read(path).unwrap_or_else(|_| panic!("{} was written", path.display()));
    let offset = u32::from_le_bytes(raw[10..14].try_into().unwrap()) as usize;
    let width = i32::from_le_bytes(raw[18..22].try_into().unwrap()) as usize;
    let height = i32::from_le_bytes(raw[22..26].try_into().unwrap()).unsigned_abs() as usize;
    let bpp = u16::from_le_bytes(raw[28..30].try_into().unwrap()) as usize / 8;
    assert!(bpp == 3 || bpp == 4, "unexpected BMP bytes-per-pixel {bpp}");
    let row_stride = (width * bpp).div_ceil(4) * 4;
    let at = offset + (height / 2) * row_stride + (width / 2) * bpp;
    let b = raw[at];
    let g = raw[at + 1];
    let r = raw[at + 2];
    (r, g, b)
}

fn dominant(rgb: (u8, u8, u8)) -> &'static str {
    let (r, g, b) = (rgb.0 as i16, rgb.1 as i16, rgb.2 as i16);
    if r > g + 50 && r > b + 50 {
        "red"
    } else if g > r + 50 && g > b + 50 {
        "green"
    } else if b > r + 50 && b > g + 50 {
        "blue"
    } else {
        "other"
    }
}

fn frame_colours(came: &WhatCameBack, root: &Path) -> Vec<(String, (u8, u8, u8), &'static str)> {
    let mut names: Vec<String> = came
        .in_the_jobs_folder
        .iter()
        .filter(|name| name.ends_with(".bmp"))
        .cloned()
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|name| {
            let rgb = center_rgb(&root.join("job").join(&name));
            (name, rgb, dominant(rgb))
        })
        .collect()
}

fn payload_for(camera: Option<&str>) -> smoozy_render_settings_machine::payload::Payload {
    let mut payload = an_untouched_payload();
    let to_anchor = AnchorState::ToAnchor {
        provenance: Provenance::AKeptSetup {
            the_old_job: "desk-camera".to_string(),
        },
    };
    payload.scene = Some(SceneEntry {
        name: ExactName::as_the_reading_produced_it("Scene"),
        anchor: to_anchor.clone(),
    });
    payload.camera = camera.map(|name| CameraEntry {
        name: ExactName::as_the_reading_produced_it(name),
        anchor: to_anchor,
    });
    payload
}

#[test]
#[ignore = "run by hand at the desk with Blender 5.0.1, 5.2.4 and 5.3.0, one at a time"]
fn chosen_camera_renders_every_frame_with_and_without_markers_in_real_blenders() {
    let out = the_folder().join("camera-want-2");
    for (named, blender) in the_blenders(&["5.0", "5.2", "5.3"]) {
        println!("{named}: {}", blender.display());
        let here = out.join(named);

        let with_markers = make_camera_blend(&blender, &here, "with_markers", true);
        let no_markers = make_camera_blend(&blender, &here, "no_markers", false);
        let with_markers_before = std::fs::read(&with_markers).unwrap();
        let no_markers_before = std::fs::read(&no_markers).unwrap();

        // 1. Default (payload.camera = None) on scene with camera-bound markers:
        //    reading reports both scenes' cameras & marker flags; render emits
        //    nothing new and markers still switch cameras red -> green -> blue.
        let run_default = here.join("default-with-markers");
        let came_default = one_job_whole(
            &blender,
            &with_markers,
            &run_default,
            "Scene",
            &payload_for(None),
            vec![1, 2, 3],
            Vec::new(),
            None,
            Vec::new(),
        );
        assert_eq!(came_default.not_launched, None, "{named} default launched");
        assert_eq!(came_default.the_renders_status, Some(0), "{named} default exit 0");
        let settings = &came_default
            .the_composed
            .as_ref()
            .expect("reading")
            .reading
            .settings
            .0;
        let scenes = settings["scenes"].as_array().expect("two scenes");
        let main_scene = scenes.iter().find(|s| s["name"] == "Scene").expect("Scene");
        let other_scene = scenes
            .iter()
            .find(|s| s["name"] == "OtherScene")
            .expect("OtherScene");
        assert_eq!(
            main_scene["cameras"],
            serde_json::json!(["Cam_Blue", "Cam_Green", "Cam_Red"])
        );
        assert_eq!(main_scene["active_camera"], serde_json::json!("Cam_Red"));
        assert_eq!(main_scene["has_camera_bound_markers"], serde_json::json!(true));
        assert_eq!(other_scene["cameras"], serde_json::json!(["Cam_Other"]));
        assert_eq!(other_scene["active_camera"], serde_json::json!("Cam_Other"));
        assert_eq!(other_scene["has_camera_bound_markers"], serde_json::json!(false));
        assert!(
            !came_default.the_renders_output.contains("\"markers_cleared\""),
            "{named}: default must emit no camera instruction"
        );
        let default_colours = frame_colours(&came_default, &run_default);
        println!("    {named} default (markers): {default_colours:?}");
        assert_eq!(
            default_colours.iter().map(|c| c.2).collect::<Vec<_>>(),
            vec!["red", "green", "blue"],
            "{named}: default must preserve timeline markers"
        );

        // 2. Chosen camera Cam_Blue on scene WITH camera-bound markers:
        //    markers cleared (3), every frame blue, .blend unchanged.
        let run_override_markers = here.join("override-with-markers");
        let came_override = one_job_whole(
            &blender,
            &with_markers,
            &run_override_markers,
            "Scene",
            &payload_for(Some("Cam_Blue")),
            vec![1, 2, 3],
            Vec::new(),
            None,
            Vec::new(),
        );
        assert_eq!(came_override.not_launched, None, "{named} override launched");
        assert_eq!(came_override.the_renders_status, Some(0), "{named} override exit 0");
        assert!(
            came_override.the_renders_output.contains("\"markers_cleared\": 3"),
            "{named}: expected 3 markers cleared in {}",
            came_override.the_renders_output
        );
        let override_colours = frame_colours(&came_override, &run_override_markers);
        println!("    {named} override Cam_Blue (markers): {override_colours:?}");
        assert_eq!(
            override_colours.iter().map(|c| c.2).collect::<Vec<_>>(),
            vec!["blue", "blue", "blue"],
            "{named}: Cam_Blue must render every frame over camera markers"
        );
        assert_eq!(
            std::fs::read(&with_markers).unwrap(),
            with_markers_before,
            "{named}: saved .blend with markers must never be modified"
        );

        // 3. Chosen camera Cam_Blue on scene WITHOUT markers:
        //    no marker clearing runs (0), every frame blue, .blend unchanged.
        let run_override_plain = here.join("override-no-markers");
        let came_plain = one_job_whole(
            &blender,
            &no_markers,
            &run_override_plain,
            "Scene",
            &payload_for(Some("Cam_Blue")),
            vec![1, 2, 3],
            Vec::new(),
            None,
            Vec::new(),
        );
        assert_eq!(came_plain.not_launched, None, "{named} plain override launched");
        assert_eq!(came_plain.the_renders_status, Some(0), "{named} plain override exit 0");
        let plain_scene = came_plain
            .the_composed
            .as_ref()
            .expect("reading")
            .reading
            .settings
            .0["scenes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["name"] == "Scene")
            .unwrap();
        assert_eq!(plain_scene["has_camera_bound_markers"], serde_json::json!(false));
        assert!(
            came_plain.the_renders_output.contains("\"markers_cleared\": 0"),
            "{named}: expected 0 markers cleared when scene has none"
        );
        let plain_colours = frame_colours(&came_plain, &run_override_plain);
        println!("    {named} override Cam_Blue (no markers): {plain_colours:?}");
        assert_eq!(
            plain_colours.iter().map(|c| c.2).collect::<Vec<_>>(),
            vec!["blue", "blue", "blue"],
            "{named}: Cam_Blue must render every frame without markers"
        );
        assert_eq!(
            std::fs::read(&no_markers).unwrap(),
            no_markers_before,
            "{named}: saved .blend without markers must never be modified"
        );

        // 4. Camera living only in OtherScene fails P1a before render instruction.
        let run_missing = here.join("missing-camera");
        let came_missing = one_job_whole(
            &blender,
            &with_markers,
            &run_missing,
            "Scene",
            &payload_for(Some("Cam_Other")),
            vec![1],
            Vec::new(),
            None,
            Vec::new(),
        );
        println!("    {named} Cam_Other on Scene: not_launched={:?}", came_missing.not_launched);
        assert!(
            came_missing.not_launched.is_some(),
            "{named}: camera from another scene must fail P1a before render"
        );
        assert!(
            frame_colours(&came_missing, &run_missing).is_empty(),
            "{named}: failed P1a must write no frame"
        );
    }
}
