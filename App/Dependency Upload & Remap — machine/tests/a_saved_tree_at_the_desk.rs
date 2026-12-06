//! `Dependency Upload & Remap` G6g–G6h in a real Blender, with isolated settings.
#![cfg(unix)]
use smoozy_dependencies_machine::check_script::{
    between_the_sentinels, the_check_readings_script, the_words_of_the_check_reading,
};
use std::{
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
};

struct Desk {
    root: PathBuf,
    blender: String,
    read_only: Option<PathBuf>,
}
impl Desk {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "smoozy-saved-tree-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        Self {
            root,
            blender: std::env::var("SMOOZY_DESK_BLENDER").expect("SMOOZY_DESK_BLENDER"),
            read_only: None,
        }
    }
    fn run(&self, args: &[std::ffi::OsString]) -> std::process::Output {
        let mut command = Command::new(&self.blender);
        #[cfg(target_os = "macos")]
        if let Some(public) = self.read_only.as_ref() {
            let home = serde_json::to_string(&std::env::var("HOME").expect("home")).unwrap();
            let public = serde_json::to_string(public.to_str().expect("public folder")).unwrap();
            let profile = format!("(version 1)(allow default)(deny network*)(deny file-write* (subpath {home}))(deny file-read* (require-all (subpath {home})(require-not (subpath {public}))))");
            command = Command::new("/usr/bin/sandbox-exec");
            command.args(["-p", &profile]).arg(&self.blender);
        }
        let out = command
            .current_dir(&self.root)
            .args(args)
            .env_remove("OCIO")
            .env_remove("BLENDER_OCIO")
            .env("BLENDER_USER_CONFIG", self.root.join("config"))
            .env("BLENDER_USER_SCRIPTS", self.root.join("scripts"))
            .env("BLENDER_USER_DATAFILES", self.root.join("datafiles"))
            .env("BLENDER_USER_EXTENSIONS", self.root.join("extensions"))
            .env("TMPDIR", &self.root)
            .output()
            .expect("Blender starts");
        assert!(
            out.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        out
    }
    fn read(&self, file: &Path) -> serde_json::Value {
        let script = self.root.join("reading.py");
        let load = self.root.join("before.py");
        std::fs::write(&script, the_check_readings_script()).unwrap();
        std::fs::write(&load, "").unwrap();
        let args = the_words_of_the_check_reading(
            file.as_os_str().as_bytes(),
            load.as_os_str().as_bytes(),
            script.as_os_str().as_bytes(),
        );
        let args: Vec<_> = args
            .into_iter()
            .map(|x| std::ffi::OsStr::from_bytes(&x).to_os_string())
            .collect();
        let out = self.run(&args);
        serde_json::from_slice(between_the_sentinels(&out.stdout).expect("complete reading"))
            .unwrap()
    }
}
impl Drop for Desk {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
const MAKER: &str = r#"
import bpy, os, sys
root=sys.argv[sys.argv.index('--')+1]
places={'leaf':'assets/leaf.blend','anim':'animation/anim.blend','fx':'effects/fx.blend','top':'top.blend'}
for name, children in [('leaf',[]),('anim',['leaf']),('fx',['leaf']),('top',['anim','fx'])]:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    dest=os.path.join(root,places[name]); os.makedirs(os.path.dirname(dest),exist_ok=True)
    collection=bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(collection)
    for child in children:
        with bpy.data.libraries.load(os.path.join(root,places[child]),link=True,relative=True) as (source, target): target.collections=[child]
        collection.children.link(target.collections[0])
    image=bpy.data.images.new(name+'.png',8,8)
    image.filepath='//'+name+'.png'; image.source='FILE'; image.use_fake_user=True
    mesh=bpy.data.meshes.new(name); mesh.from_pydata([(0,0,0),(1,0,0),(0,1,0)],[],[(0,1,2)])
    obj=bpy.data.objects.new(name,mesh); collection.objects.link(obj)
    material=bpy.data.materials.new(name); material.use_nodes=True
    material.node_tree.nodes.new('ShaderNodeTexImage').image=image; mesh.materials.append(material)
    text=bpy.data.texts.new('saved.json'); text.filepath='//saved.json'
    script=bpy.data.texts.new('start.py')
    script.write("import bpy\nbpy.data.texts.new('made.json').filepath='//made.json'\n")
    script.use_module=True
    bpy.ops.wm.save_as_mainfile(filepath=dest)
"#;
#[test]
#[ignore = "runs one real Blender selected by SMOOZY_DESK_BLENDER"]
fn each_file_in_a_saved_tree_owns_its_references_at_the_desk() {
    let desk = Desk::new();
    let maker = desk.root.join("make.py");
    std::fs::write(&maker, MAKER).unwrap();
    desk.run(&[
        "-b".into(),
        "--factory-startup".into(),
        "--python-exit-code".into(),
        "63".into(),
        "--python".into(),
        maker.into_os_string(),
        "--".into(),
        desk.root.clone().into_os_string(),
    ]);
    for (file, image, libraries) in [
        ("top.blend", "top.png", vec!["anim.blend", "fx.blend"]),
        ("animation/anim.blend", "anim.png", vec!["leaf.blend"]),
        ("effects/fx.blend", "fx.png", vec!["leaf.blend"]),
        ("assets/leaf.blend", "leaf.png", vec![]),
    ] {
        let doc = desk.read(&desk.root.join(file));
        let references = doc["references"].as_array().unwrap();
        let paths: Vec<String> = references
            .iter()
            .filter(|r| matches!(r["kind"].as_str(), Some("Library" | "Image" | "Text")))
            .map(|r| {
                String::from_utf8(
                    r["recorded"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| x.as_u64().unwrap() as u8)
                        .collect(),
                )
                .unwrap()
            })
            .collect();
        let mut names: Vec<_> = paths
            .iter()
            .map(|p| p.rsplit('/').next().unwrap())
            .collect();
        names.sort();
        let mut wanted = libraries;
        wanted.extend([image, "saved.json"]);
        wanted.sort();
        assert_eq!(names, wanted, "{file}: {doc}");
        println!("{file}: {} references, own image, saved text, direct libraries; no indirect image, library or script-made text", names.len());
    }
}
#[test]
#[cfg(target_os = "macos")]
#[ignore = "read-only public fixture supplied in SMOOZY_DESK_PUBLIC_FILE"]
fn the_public_file_is_read_without_writing_to_its_folder() {
    let mut desk = Desk::new();
    let file = PathBuf::from(
        std::env::var_os("SMOOZY_DESK_PUBLIC_FILE").expect("SMOOZY_DESK_PUBLIC_FILE"),
    );
    desk.read_only = Some(file.parent().unwrap().to_path_buf());
    let before = std::fs::metadata(&file).unwrap();
    let doc = desk.read(&file);
    let after = std::fs::metadata(&file).unwrap();
    assert_eq!(
        (before.len(), before.modified().unwrap()),
        (after.len(), after.modified().unwrap())
    );
    assert!(!doc["references"].as_array().unwrap().is_empty());
    println!(
        "public file: complete reading, {} references; file unchanged",
        doc["references"].as_array().unwrap().len()
    );
}
