//! Runs the generated Python against made-up data, never Blender.
#![cfg(not(windows))]

use smoozy_dependencies_machine::{check_script::the_check_readings_script, material::the_material_python};
use std::{io::Write, process::{Command, Stdio}};

fn python(code: &str) {
    let mut child = Command::new("python3").arg("-").stdin(Stdio::piped())
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(code.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}

#[test]
fn each_reading_owns_only_its_saved_references_in_a_linked_tree() {
    let script = serde_json::to_string(&the_check_readings_script()).unwrap();
    python(&format!(r#"
import os, sys, types, tempfile, contextlib, io, json
from types import SimpleNamespace as NS
class Block:
    def __init__(self, name, filepath='', library=None, indirect=False):
        self.name, self.filepath, self.library = name, filepath, library
        self.is_library_indirect = indirect
    def as_pointer(self): return id(self)
class Library(Block): pass
class Image(Block): pass
class Text(Block): pass
class Scene(Block): pass
bpy = types.ModuleType('bpy')
sys.modules['bpy'] = bpy
bpy.types = NS(Scene=Scene, Image=Image)
bpy.utils = NS(system_resource=lambda _: '')
script = {script}
with tempfile.TemporaryDirectory() as root:
    # Top links anim and fx; both reach leaf. Each file has its own image.
    graph = {{'top': ['anim', 'fx'], 'anim': ['leaf'], 'fx': ['anim', 'leaf'], 'leaf': []}}
    for name in graph:
        with open(os.path.join(root, name+'.blend'), 'wb') as f: f.write(b'made-up file')
    for modern in (False, True):
        for name, children in graph.items():
            data = NS(filepath=os.path.join(root, name+'.blend'))
            for collection in ('libraries','images','sounds','fonts','movieclips','volumes','cache_files','texts','objects','node_groups','scenes','materials','worlds','lights','textures','linestyles'):
                setattr(data, collection, [])
            direct = [Library(child, '//'+child+'.blend') for child in children]
            indirect = Library('indirect', '//other/leaf.blend')
            # A parent of None is not proof of a direct reference (Dependencies 13).
            for lib in direct+[indirect]: lib.parent=None
            linked_ids = [Block('linked', library=lib) for lib in direct]
            linked_ids += [Block('indirect', library=indirect, indirect=True)]
            own_image = Image('own', '//'+name+'.png')
            foreign_image = Image('foreign', '//foreign.png', indirect, indirect=True)
            saved_text = Text('saved.settings.json', '//saved.settings.json')
            made_text = Text('folder.settings.json', '//folder.settings.json')
            # Both the import and nested walks must honour the linked owner.
            data.node_groups=[]
            for linked, prefix in ((None, 'own'), (indirect, 'foreign')):
                tree=Block(prefix+'tree', library=linked)
                socket=NS(name='Path', default_value='//'+prefix+'.stl', is_linked=False)
                node=NS(name='import', bl_idname='GeometryNodeImportSTL', inputs=[socket])
                ies=Block('ies', '//'+prefix+'.ies')
                ies.bl_idname='ShaderNodeTexIES'
                tree.nodes=[node,ies]
                data.node_groups.append(tree)
            packed=Library('packed', '//packed.blend')
            packed.is_archive=True
            packed_image=Image('packed-outside', '//packed-outside.png', packed)
            data.libraries=direct+[indirect]+[packed]
            data.images=[own_image, foreign_image, packed_image]
            data.texts=[saved_text, made_text]
            data.user_map=lambda: {{one: set() for one in linked_ids+[own_image,foreign_image,saved_text,made_text]}}
            data.file_path_map=lambda **_: {{one: {{one.filepath}} for one in data.libraries+data.images+data.texts}}
            @contextlib.contextmanager
            def load(path):
                source=NS(texts=['saved.settings.json'])
                if modern: source.libraries=[NS(filepath=lib.filepath, is_archive=False) for lib in direct]
                yield source, NS()
            class Libraries(list): pass
            data.libraries=Libraries(data.libraries)
            data.libraries.load=load
            sys.modules["smoozy_saved_file"]=NS(texts={{"saved.settings.json"}},libraries={{os.path.normpath(os.path.join(root,lib.filepath[2:])) for lib in direct+[indirect]}} if modern else None)
            bpy.data=data
            bpy.path=NS(abspath=lambda path, **_: os.path.join(root, path[2:]) if path.startswith('//') else path)
            bpy.utils.blend_paths=lambda: [one.filepath for one in data.libraries+data.images+data.texts]
            out=io.StringIO()
            with contextlib.redirect_stdout(out): exec(script, {{}})
            result=json.loads(out.getvalue().split('<<<SMOOZY-DEPENDENCIES>>>')[1].split('<<<END-SMOOZY-DEPENDENCIES>>>')[0])
            actual={{bytes(one['recorded']).decode() for one in result['references']}}
            wanted={{'//'+child+'.blend' for child in children}} | {{'//'+name+'.png', '//saved.settings.json', '//own.stl', '//own.ies', '//packed-outside.png'}}
            assert actual==wanted, (modern, name, actual, wanted)
"#));
}

#[test]
fn a_pair_already_at_its_destination_is_in_place_and_only_absence_is_missing() {
    use smoozy_dependencies_machine::{bytes::{MachineLocation, RecordedLocation}, check::Kind,
        remap::{compose_pair, NewLocation, RemapMaterial}};
    use smoozy_render_settings_machine::file_half::BlenderIdentity;
    use smoozy_server_setup_machine::blender::Version;
    use smoozy_state::identities::{Identity, IdentityKind};
    let pairs = [(Kind::Library, b"/server/library.blend".as_slice()), (Kind::Image, b"/server/image.png")].map(|(kind, new)| {
        compose_pair(kind, "filepath", &RecordedLocation::as_the_reading_carried_it(b"//old"),
            if kind==Kind::Library { NewLocation::AFixedCopy(MachineLocation::composed(new.to_vec())) }
            else { NewLocation::AMirror(MachineLocation::composed(new.to_vec())) }).unwrap()
    });
    let material=RemapMaterial::composed(&Identity::issue(IdentityKind::Job).unwrap(),
        &BlenderIdentity { path: "/unused".into(), version: Version { major:5,minor:3,patch:0 } }, pairs.to_vec());
    let script=serde_json::to_string(&the_material_python(&material)).unwrap();
    python(&format!(r#"
import sys, types, os, tempfile, contextlib, io, json
from types import SimpleNamespace as NS
bpy=types.ModuleType('bpy'); sys.modules['bpy']=bpy
script={script}
with tempfile.TemporaryDirectory() as root:
    def absolute(path, **_):
        if path.startswith('//'): return os.path.join(root,path[2:])
        return path
    bpy.path=NS(abspath=absolute)
    # Destinations are real throwaway files. Nothing under /server is used.
    for name in ('library.blend','image.png'):
        with open(os.path.join(root,name),'wb') as f: f.write(b'present')
    for state in ('held', 'present', 'absent'):
        data=NS(libraries=[], images=[], objects=[], scenes=[], node_groups=[])
        for collection in ('materials','worlds','lights','textures','linestyles'): setattr(data,collection,[])
        bpy.data=data
        code=script
        # Change pair data, never generated Python text or a real server path.
        ns={{}}
        head, body=code.split('PAIRS = ',1)
        exec(head, ns)
        encoded, body=body.split('\n',1)
        pairs=eval(encoded,ns)
        for pair in pairs:
            name=os.path.basename(bytes(pair['new_location']).decode())
            path=os.path.join(root, name if state!='absent' else 'gone-'+name)
            pair['new_location']=list(os.fsencode(path))
        ns['PAIRS']=pairs
        if state=='held':
            def reload(): raise AssertionError('an in-place library was reloaded')
            data.libraries=[NS(filepath='//library.blend', library=None, reload=reload)]
            data.images=[NS(filepath=os.path.join(root,'image.png'),library=None)]
        out=io.StringIO()
        with contextlib.redirect_stdout(out): exec(body,ns)
        lines=[json.loads(line.split(' ',1)[1]) for line in out.getvalue().splitlines()]
        assert len(lines)==2
        for line in lines:
            assert line['applied']==(state=='held'), (state,line)
            assert line.get('missing')==(state=='absent'), (state,line)
            assert not line['reloaded']
"#));
}

#[test]
fn literal_path_characters_do_not_hide_absence_and_checked_sets_stay_untestable() {
    use smoozy_dependencies_machine::remap::RemapMaterial;
    use smoozy_render_settings_machine::file_half::BlenderIdentity;
    use smoozy_server_setup_machine::blender::Version;
    use smoozy_state::identities::{Identity, IdentityKind};
    let material = RemapMaterial::composed(
        &Identity::issue(IdentityKind::Job).unwrap(),
        &BlenderIdentity { path: "/unused".into(), version: Version { major: 5, minor: 3, patch: 0 } },
        vec![],
    );
    let script = serde_json::to_string(&the_material_python(&material)).unwrap();
    python(&format!("script = {script}\n{}", include_str!("literal_paths_and_sets.py")));
}

#[test]
fn the_checks_set_decision_survives_material_storage_and_older_pairs_are_literal() {
    use smoozy_dependencies_machine::{bytes::{MachineLocation, RecordedLocation}, check::Kind,
        remap::{compose_pair, NewLocation, Pair}};
    let mut pair = compose_pair(Kind::Image, "filepath",
        &RecordedLocation::as_the_reading_carried_it(b"//frames/frame_0001.png"),
        NewLocation::AMirror(MachineLocation::composed(b"/assets/frame_0001.png".to_vec()))).unwrap();
    pair.is_set = true;
    let mut written = serde_json::to_value(&pair).unwrap();
    assert_eq!(serde_json::from_value::<Pair>(written.clone()).unwrap(), pair);
    written.as_object_mut().unwrap().remove("is_set");
    assert!(!serde_json::from_value::<Pair>(written).unwrap().is_set);
}
