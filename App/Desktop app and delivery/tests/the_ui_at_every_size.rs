//! Remaining UI-size findings: real page builders and styles in headless Chrome.
//! No desktop session, record, or server is opened. Each page has a deadline.
use std::{path::{Path, PathBuf}, time::Duration};

fn draw(finding: &str, window: (u32, u32), script: &str) {
    draw_keeping(finding, window, &[], script)
}

/// **As `draw`, with the named page modules left real** rather than stood in
/// for — the third builder's screens (Settings, Telegram, Set up, Render
/// Settings) are drawn by their own modules. The stand-ins record what a
/// module registers, so a test can draw a screen and tell it an event.
fn draw_keeping(finding: &str, window: (u32, u32), keep: &[&str], script: &str) {
    draw_in(finding, window, keep, script, &[("light", "light", &[]), ("dark", "dark", &[])])
}

/// **As `draw_keeping`, in the named themes.** Each is a label, the page's
/// `data-theme` (`system` matches neither override, so the colour-scheme media
/// query decides) and Chrome's own flags, such as `--force-dark-mode` for a
/// dark system or `--force-prefers-reduced-motion`.
fn draw_in(finding: &str, window: (u32, u32), keep: &[&str], script: &str, themes: &[(&str, &str, &[&str])]) {
    draw_in_mode(finding, window, keep, script, themes, true);
}

fn draw_with_scrollbars(finding: &str, window: (u32, u32), keep: &[&str], script: &str) {
    draw_in_mode(finding, window, keep, script, &[("light", "light", &[]), ("dark", "dark", &[])], false);
}

/// **The drawing's folder goes when the drawing ends**, passed or failed: each
/// whole-workspace run left ~2–3 GB of these in the temp folder. Added
/// 2026-12-01 by the build runner.
struct TheFolderGoes(PathBuf);

impl Drop for TheFolderGoes {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn draw_in_mode(finding: &str, window: (u32, u32), keep: &[&str], script: &str, themes: &[(&str, &str, &[&str])], hide_scrollbars: bool) {
    let Some(chrome) = [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser",
        "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
    ].into_iter().map(PathBuf::from).find(|p| p.exists()) else {
        eprintln!("SKIPPED: no Chrome; {finding} was not drawn"); return;
    };
    static BROWSER: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _browser = BROWSER.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let folder = std::env::temp_dir().join(format!("smoozy-ui-size-{finding}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let _goes = TheFolderGoes(folder.clone());
    let web = std::env::var_os("SMOOZY_UI_SIZE_WEB").map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("web"));
    for entry in std::fs::read_dir(web).unwrap() {
        let path = entry.unwrap().path();
        if matches!(path.extension().and_then(|s| s.to_str()), Some("js" | "css")) {
            std::fs::copy(&path, folder.join(path.file_name().unwrap())).unwrap();
        }
    }
    for (file, more) in [
        ("the-rail.js", "\nexport { aServerRow };\n"),
        ("files.js", "\nexport { aRow, theListingIsDrawn, theListIsDrawn, theHoverLineIsShown, anEditingRow, theActIsAnswered, theCrumbsAreDrawn, theUploadSpaceBox };\nexport function arrange(h, l, answer, edit) { host=h; list=l; said=answer; editing=edit; server='made-up'; }\nexport function arrangeTheCrumbs(c) { crumbs=c; }\nexport { theToolbarIsDrawn, aFileActRuns, theUploadLineIsDrawn, thePendingFileActIsDrawn }; export function roughTools(t) { tools=t; } export function roughServer(s) { server=s; } export function roughPath(r,p) { theRowsPaths.set(r,p.join(',')); } export function liveFolder(p) { folder=p; } export function livePaste(k) { thePasteKind=k; } export { aPathIsBusy, theActIsAnsweredOn, theBottomBarIsDrawn };"),
        ("keys.js", "\nexport { theVerdictIsDrawn };"),
        ("transfers.js", "\nexport { aBox, theFormatBoxIsDrawn, aRequest, theScreenIsDrawn, theDownloadAnswered, theStopBoxIsOpened };"),
        ("render-settings.js", "\nexport { theTip, aRowIsDrawnInto, theHeaderIsDrawn, theFoot, theCameraInto, theTextureLimit }; export function roughHeld(s,h) { panels.set(s,h); }"),
        ("set-up.js", "\nexport { theInstallBoxIsDrawn };"),
        ("set-up.js", "\nexport { theRunCardIsDrawn };"),
        ("servers.js", "\nexport { theConnectControl, theEditDialogIsDrawn, theWorkColumn };"),
        ("menus.js", "\nexport { theMenusAreDrawn };"),
        ("the-dependency-check.js", "\nexport { theHeadIsDrawn, theTools, aFoldedGroup, aRow, theProgressesAreDrawn, theRegistration, thePanelFor, theTabRowIsDrawn, theRowsMenuIsOpened, theMayNotFitIsDrawn, theOverwriteIsDrawn };"),
    ] {
        use std::io::Write;
        std::fs::OpenOptions::new().append(true).open(folder.join(file)).unwrap().write_all(more.as_bytes()).unwrap();
    }
    for (file, text) in [
        ("event-route.js", "export function whenTold(kind, handler) { ((window.__told ||= {})[kind] ||= []).push(handler); } export function theRouteIsOpen() {}"),
        ("the-rail.js", "export const TRANSFERS='transfers', A_SERVER='server', ALL_SERVERS='servers', SETTINGS='settings', THE_HISTORY='history', THE_QUEUE='queue'; export function theRowsFigureIs() {} export function aScreenIsRegistered(screen) { (window.__screens ||= []).push(screen); } export function theCurrentPlaceIs() {} export function theCurrentPlace() { return window.__sizeTestPlace || null; } export function theRailIsReadAgain() {}"),
        ("a-server.js", "export const FILES='files', SET_UP='set-up', RENDER_SETTINGS='render-settings', THE_DEPENDENCY_CHECK='the-check'; export function theServerWillOpenOn() {} export function thePanelOverItIsCollapsed() {} export function theJobDiskWasRead() {} export function aTabIsRegistered(tab) { (window.__tabs ||= []).push(tab); } export function aPanelIsOpenOver() {return false;} export function theCurrentTabIs() {} export function theServersAreAskedForAgain() {} export function aPanelIsRegistered() {} export function thePanelCollapsesAsItsChevronDoes() {} export function thePanelIsPutAway() {} export function thePanelIsOpenedOver() {} export function theStripReads() {}"),
        ("the-dependency-check.js", "export function theCheckIsOpenedOn() {} export function theCheckIsShownOn() {}"),
        ("render-settings.js", "export function theSettingsAreOpenedOn() {}"),
        ("transfers.js", "export function aTransferIsAskedFor() {} export function theTransfersAreShown() {} export function theFormatBoxIsOpenedFor() {} export function theFormatBoxIsOpenedForAFile() {}"),
        ("settings.js", "export const TRANSFERS_SECTION='transfers', SEARCH_FOLDERS_SECTION='folders'; export function theSettingsSectionIsOpened() {}"),
        ("the-history.js", "export function theHistoryEntryIsOpened() {}"),
    ] {
        if file == "transfers.js" && finding == "C-22" { continue; }
        if keep.contains(&file) { continue; }
        std::fs::write(folder.join(file), text).unwrap();
    }
    // **A module the test names on an `import` line loads with the page**, as
    // the page's own do: one loaded later by `import()` raced Chrome's
    // virtual clock, and a large one lost.
    let (imports, body): (Vec<&str>, Vec<&str>) = script.lines().partition(|line| line.trim_start().starts_with("import "));
    let picture_folder = std::env::var_os("SMOOZY_UI_SIZE_PICTURES").map(PathBuf::from);
    let page = PAGE.replace("TEST_IMPORTS", &imports.join("\n"))
        .replace("TAKING_PICTURES", if picture_folder.is_some() { "true" } else { "false" })
        .replace("TEST_SCRIPT", &body.join("\n"));
    std::fs::write(folder.join("index.html"), page).unwrap();
    let mut faults = Vec::new();
    for &(label, theme, flags) in themes {
        let before = std::env::var_os("SMOOZY_UI_SIZE_WEB").is_some();
        let mut command = std::process::Command::new(&chrome);
        command.args(["--headless", "--disable-gpu", "--no-first-run", "--allow-file-access-from-files", "--virtual-time-budget=5000"])
            .arg(format!("--window-size={},{}", window.0, window.1))
            .arg(format!("--user-data-dir={}", folder.join(format!("profile-{label}")).display()))
            .args(flags);
        if hide_scrollbars {
            command.arg("--hide-scrollbars");
        }
        if let Some(ref pictures) = picture_folder {
            std::fs::create_dir_all(pictures).unwrap();
            command.arg(format!("--screenshot={}", pictures.join(format!("{finding} {}, {}x{} {label}.png", if before {"before"} else {"after"}, window.0, window.1)).display()));
        }
        command.arg("--dump-dom");
        let dump = folder.join(format!("dump-{label}.html"));
        let mut child = command.arg(format!("file://{}#{theme}", folder.join("index.html").to_string_lossy().replace(' ', "%20")))
            .stdout(std::fs::File::create(&dump).unwrap()).stderr(std::fs::File::create(folder.join(format!("errors-{label}.txt"))).unwrap()).spawn().unwrap();
        let pid = child.id();
        let (stop, deadline) = std::sync::mpsc::channel::<()>();
        let guard = std::thread::spawn(move || {
            if deadline.recv_timeout(Duration::from_secs(60)).is_err() {
                #[cfg(unix)] let _ = std::process::Command::new("kill").args(["-TERM", &pid.to_string()]).status();
                #[cfg(windows)] let _ = std::process::Command::new("taskkill").args(["/PID", &pid.to_string(), "/T", "/F"]).status();
            }
        });
        let status = child.wait().unwrap(); let _ = stop.send(()); guard.join().unwrap();
        assert!(status.success(), "Chrome failed: {finding}: {}", std::fs::read_to_string(folder.join(format!("errors-{label}.txt"))).unwrap());
        let dump = std::fs::read_to_string(dump).unwrap();
        let read = dump.split("<pre id=\"out\" hidden=\"\">").nth(1).and_then(|s| s.split("</pre>").next()).expect("Chrome answered");
        let read = read.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">");
        let read: serde_json::Value = serde_json::from_str(&read).unwrap();
        if read != serde_json::json!([]) { faults.push(format!("{finding}, {label}: {read}")); }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

const PAGE: &str = r#"<!doctype html><html data-theme="light"><head><meta charset="utf-8"><link rel="stylesheet" href="smoozy.css">
<style>html,body{height:100%;margin:0;overflow:hidden}#host{height:100%;position:relative}#list{height:100%;overflow:auto}#out{display:none}</style></head>
<body><div class="files" id="host"><div class="flist" id="list"></div></div><pre id="out" hidden></pre>
<script>window.__TAURI__={core:{invoke:()=>Promise.resolve(null)}};</script>
<script type="module">
import * as files from './files.js'; import * as keys from './keys.js';
TEST_IMPORTS
document.documentElement.dataset.theme=location.hash.slice(1);
const faults=[]; const check=(yes,why)=>{if(!yes)faults.push(why)};
const host=document.getElementById('host'), list=document.getElementById('list');
const box=e=>e.getBoundingClientRect(); const words=(...pieces)=>({pieces:pieces.map(said=>({said}))});
const middleX=rect=>(rect.left+rect.right)/2;
const textBounds=node=>{
  const range=document.createRange(); range.selectNodeContents(node);
  return range.getBoundingClientRect();
};
const sameButtonBox=(button,before,label)=>{
  const at=box(button);
  for (const axis of ['left','top','width','height']) {
    check(at[axis]===before[axis],label+' button '+axis+': '+before[axis]+' → '+at[axis]);
  }
};
const checkConnectCentre=(button,label)=>{
  const outer=box(button), group=box(button.querySelector('.cgroup'));
  const dot=box(button.querySelector('.cdot')), words=button.querySelector('.cnow');
  const text=textBounds(words), centre=(dot.left+text.right)/2;
  check(words.textContent===label&&button.textContent===label,label+' is not the only label: '+button.textContent);
  check(Math.abs(middleX(group)-middleX(outer))<=1,label+' group is off centre');
  check(Math.abs(centre-middleX(outer))<=1,label+' ring and words are off centre');
  check(dot.left>=outer.left&&text.right<=outer.right,label+' overflows the button');
  return centre;
};
const connectionStates=[
  {label:'Connect',act:'connect'},
  {label:'Connected',act:'disconnect',on_hover:'Disconnect'},
  {label:'Disconnect',act:'disconnect'},
  {label:'Reconnecting…',act:'disconnect',on_hover:'Disconnect'},
  {label:'Restarting',act:'disconnect',unavailable:true},
  {label:'Connect and set up',act:'connect-and-set-up'},
  {label:'Connect',act:'connect',unavailable:true},
];
const checkConnectionStates=(mount,compare,server)=>{
  let before;
  for (const conn of connectionStates) {
    const button=mount({server,the_connection:conn,the_connection_is_coming_back:conn.label==='Reconnecting…'});
    before??=box(button);
    const checkState=label=>{
      sameButtonBox(button,before,label);
      compare(button,label,checkConnectCentre(button,label));
    };
    checkState(conn.label);
    button.dispatchEvent(new Event('mouseenter'));
    checkState(conn.on_hover||conn.label);
    if (!conn.unavailable) {
      button.focus({preventScroll:true});
      checkState(conn.on_hover||conn.label);
    }
    button.dispatchEvent(new Event('mouseleave'));
    checkState(conn.unavailable?conn.label:conn.on_hover||conn.label);
    button.blur();
    checkState(conn.label);
  }
  const busy=mount({server,the_connection:connectionStates[0],the_connect_is_underway:true});
  sameButtonBox(busy,before,'Connecting');
  const spin=busy.querySelector('.spin');
  check(spin&&Math.abs(middleX(box(spin))-middleX(box(busy)))<=1,'the connecting spinner is off centre');
};
const value=value=>({value});
const headers={name:'Name',kind:'Kind',size:'Size',changed:'Changed',sorted_by:'name'};
const row=(name)=>({name:{shown:name,bytes:Array.from(new TextEncoder().encode(name))},path:{shown:'/'+name,bytes:[47,1]},icon:'blend',kind:'File',size:'2 MB'});
const tell=(kind,said)=>((window.__told||{})[kind]||[]).forEach(handler=>handler({sequence:1,kind,subject:'run',said}));
const screen=(place)=>(window.__screens||[]).find(one=>one.place===place);
const app=(marks)=>{const shell=document.createElement('div');shell.className='app';shell.dataset.narrow=marks;document.body.prepend(shell);return shell;};
const takingPictures=TAKING_PICTURES;
// Chrome resizes during capture. After the menu checks, keep the photographed
// menu open through that resize so it shows the state measured by the test.
const keepMenuForPicture=()=>window.addEventListener('resize', event=>event.stopImmediatePropagation(), true);
try { TEST_SCRIPT } catch(e) { faults.push(e.stack || String(e)); }
document.getElementById('out').textContent=JSON.stringify(faults);
</script></body></html>"#;

#[test]
fn b23_an_unusable_keys_note_takes_only_its_text_height() {
    draw("B-23", (1180, 760), r#"
const root=document.createElement('div'); root.className='ky-row'; list.append(root);
const slot=document.createElement('div'); root.append(slot);
// The row carries its copy control, which an unusable verdict takes out (2026-12-03).
keys.theVerdictIsDrawn({root,verdictSlot:slot,copySlot:document.createElement('span'),copy:document.createElement('button'),choose:document.createElement('button'),said:{chooseItsNewLocation:'Locate…',chooseAReplacement:'Choose a replacement…',whatAReplacementCosts:'Servers using this key will use the replacement.'}},
{verdict:'unusable',row:'k1',whatIsWrong:'Permissions too open.',andWhatToDo:'Only you should be able to read this key.'});
const note=root.querySelector('.ky-note');
check(box(note).height < 60, 'the replacement note reserves '+box(note).height+' pixels');
"#);
}

#[test]
fn c03_a_long_blend_name_keeps_its_version_tag_visible() {
    draw("C-03", (1280, 720), r#"
const entry=files.aRow({...row('Kitchen_'.repeat(20)+'.blend'),saved_with:'5.3'}); list.append(entry);
const name=entry.querySelector('.fname'), tag=name.querySelector('.ver');
check(box(tag).right <= box(name).right && box(tag).left >= box(name).left, 'the version tag is outside the visible name cell');
const shown=name.firstElementChild; shown.dispatchEvent(new Event('mouseenter')); name.dispatchEvent(new Event('mouseenter'));
check((shown.title || name.title).includes('Kitchen_'.repeat(20)), 'the shortened name cannot be read in full');
const refused=files.aRow({...row('Kitchen_'.repeat(20)+'.blend'),saved_with:'5.3',refusal:{said:words('Permission denied: this file cannot be renamed.' )}}); list.append(refused);
const denied=refused.querySelector('.deny'), line=refused.querySelector('.fname-text');
check(box(denied).top>=box(line).bottom,'a refusal no longer sits below the filename');

"#);
}

#[test]
fn c08_folder_status_reads_as_a_sentence_inside_the_list() {
    draw("C-08", (681, 760), r#"
files.arrange(host,list,null,null);
files.theListingIsDrawn({headers,listing:{is:'the-folder-was-not-read',said:{pieces:[{said:'Does not exist yet:'},value('/shots/'+'Long_folder_'.repeat(18)),{said:'. No frames saved.',joins:true}]}}});
const line=list.querySelector('.fwb'); const first=line.firstElementChild;
check(box(first).height <= 30, 'the sentence opening is squeezed into a column');
check(box(line).right<=innerWidth && box(line).left>=0, 'the status extends outside the list');
check(line.scrollWidth<=line.clientWidth+1, 'a long path does not break inside the status');
"#);
}

#[test]
fn c10_a_rename_hint_and_refusal_are_brought_into_view() {
    draw("C-10", (1280, 600), r#"
list.style.height='350px'; list.style.flex='none';
const rows=Array.from({length:30},(_,i)=>({...row('file_'+i),path:{shown:'/file_'+i,bytes:[i]}}));
const edit={kind:'rename',path:[29],was:'file_29',typed:'file_29',refused:null,refusal:null};
const answer={headers,listing:{is:'rows',rows},toolbar:{rename:'Rename',around_an_act:{the_listing_saw_it:words('Name in use as of the last refresh.')}}};
files.arrange(host,list,answer,edit); files.theListIsDrawn(answer); list.scrollTop=list.scrollHeight;
const field=list.querySelector('input'); field.value='file_0'; field.dispatchEvent(new Event('input'));
check(box(list.querySelector('.fhint')).bottom<=box(list).bottom+1,'the rename hint is below the list');
files.theActIsAnswered({is:'on-the-row',editing:{refused:words('Name already exists.')}});
check(box(list.querySelector('.editing')).bottom<=box(list).bottom+1,'the rename refusal is below the list');
"#);
}

#[test]
fn c11_a_menu_explanation_stays_inside_the_right_edge() {
    draw("C-11", (1280, 760), r#"
files.arrange(host,list,null,null);
const menu=document.createElement('div'); menu.className='ctx'; menu.style.cssText='position:fixed;right:8px;top:180px';
const item=document.createElement('button'); item.textContent='Calculate size';menu.append(item);host.append(menu);
files.theHoverLineIsShown(item,[words('Set up this server to calculate folder sizes.')],'beside');
const tip=host.querySelector('.fsztip'); check(box(tip).right<=innerWidth-7,'the menu explanation extends past the right edge');
check(box(tip).left>=7,'the menu explanation extends past the left edge');
"#);
}

#[test]
fn c6_calculated_size_details_stay_inside_the_bottom_edge() {
    draw("C6", (1280, 560), r#"
files.arrange(host,list,null,null);
const cell=document.createElement('span'); cell.textContent='12.4 GB';cell.style.cssText='position:fixed;right:8px;bottom:8px';host.append(cell);
files.theHoverLineIsShown(cell,[words('1,204 files, 87 folders'),words('Some folders could not be read.')],'under');
const tip=host.querySelector('.fsztip'); check(box(tip).bottom<=innerHeight-7,'calculated-size details extend past the bottom');
check(box(tip).right<=innerWidth-7 && box(tip).left>=7,'calculated-size details extend past a side');
"#);
}

#[test]
fn c22_a_long_download_box_opens_at_its_choices() {
    draw("C-22", (681, 560), r#"
const transfers=await import('./transfers.js');
transfers.theFormatBoxIsDrawn(transfers.aBox(true), {is:'the-box',heading:'Download formats',to:'To',where_downloads_go:'Download folder',
 reading:{reads:'several-formats',intro:'Choose formats to download.',formats:Array.from({length:16},(_,i)=>({name:'format'+i,said:'OpenEXR '+i,chosen:true,where_in_the_job:'beauty/layer_'+i,files:words('240 files')})),total:words('3,840 files'),the_rest:'will download.'},
 folders:[{said:words('/Users/artist/Renders')},{said:words('/Volumes/Archive/Renders')}],somewhere_else:'Other…',cancel:'Cancel',done:'Done'},()=>{});
const body=document.querySelector('.modal .mbox'), first=body.querySelector('[role="checkbox"]');
check(document.activeElement===first,'opening the box focuses a bottom action instead of the first format');
check(box(first).top>=box(body).top && box(first).bottom<=box(body).bottom,'the first format is scrolled out of sight on open');
const label=body.querySelector('.frm > label'), folders=body.querySelector('.transfers-folders');
check(box(label).top<=box(folders).top+8,'To is centred beside the folder list');
"#);
}

#[test]
fn e08_a_blender_folder_keeps_its_distinguishing_end_visible() {
    draw("E-08", (1920, 1080), r#"
const {theValueIsDrawnInto}=await import('./the-value-drawn.js');
const table=document.createElement('div');table.className='butable';table.style.maxWidth='940px';list.append(table);
const line=document.createElement('div');line.className='burow';table.append(line);
const version=document.createElement('span');version.className='buv';version.textContent='5.3.0';line.append(version);
const folder=document.createElement('button');folder.className='bup mono golink';theValueIsDrawnInto(folder,'/opt/smoozy/blender/'+'long-folder/'.repeat(15)+'5.3.0_build_2026-11-11');line.append(folder);
const act=document.createElement('span');act.className='bua';act.textContent='Remove';line.append(act);
const text=folder.querySelector('bdi').lastElementChild || folder.querySelector('bdi');
const range=document.createRange();range.selectNodeContents(text);const end=range.getBoundingClientRect();
check(end.right<=box(folder).right+1 && end.left>=box(folder).left,'the build folder ending is clipped');
"#);
}

// ── The third builder: the items left after the second ────────────────────

/// A row of All servers as `web/servers.js` draws one, its four columns in
/// the drawing's own classes, inside a list of the given width.
const A_SERVER_ROW: &str = r#"
const theList=(marks,width)=>{host.style.display='none';const shell=app(marks);const cat=document.createElement('div');cat.className='sv-catalogue';if(marks.includes('s2'))cat.dataset.narrow='folded';cat.style.width=width+'px';const sec=document.createElement('section');sec.className='as-sec sv-sec';const one=document.createElement('div');one.className='svlist';sec.append(one);cat.append(sec);shell.append(cat);return one;};
const aServerRow=(into,label)=>{const r=document.createElement('div');r.className='svrow';into.append(r);
 r.innerHTML='<span class="svmain"><span class="svname"><span class="badge b1"></span><bdi>Night box</bdi></span></span>'
 +'<span class="svwork"><b>Rendering</b> 100_0040-lighting<span class="sub"> · 2 waiting</span></span>'
 +'<span class="svhw stale"><span>4 × RTX 4090</span><span class="sub"> · <span>last seen</span> <span class="mono">Nov 10, 08:43</span></span></span>'
 +'<span class="svacts"><button type="button" class="cbtn"><span class="cdot"></span>'+label+'</button><button type="button" class="more">···</button></span>';return r;};
const lines=(element)=>{const range=document.createRange();range.selectNodeContents(element);return new Set([...range.getClientRects()].filter(r=>r.width>0).map(r=>Math.round(r.top))).size;};
"#;

#[test]
fn b03_below_780_the_actions_column_gives_its_spare_width_back() {
    draw("B-03", (681, 760), &format!("{A_SERVER_ROW}{}", r#"
const r=aServerRow(theList('s1 s2 s3 s4',629),'Connect and set up');
const acts=r.querySelector('.svacts'), b=r.querySelector('.cbtn'), more=r.querySelector('.more');
check(box(acts).width<=190,'the actions column keeps '+box(acts).width+' pixels below 780');
check(b.scrollWidth<=b.clientWidth+1,'Connect and set up is cut');
check(box(b).right<=box(more).left+1,'Connect runs under the menu');
"#));
}

#[test]
fn b05_at_the_opening_size_a_card_line_and_a_moment_keep_one_line() {
    draw("B-05", (1180, 760), &format!("{A_SERVER_ROW}{}", r#"
const r=aServerRow(theList('',966),'Connected');
const hw=r.querySelector('.svhw'), cards=hw.querySelector(':scope > span:first-child'), moment=hw.querySelector('.sub > .mono:last-child');
check(lines(cards)===1,'the card line takes '+lines(cards)+' lines at the opening size');
check(lines(moment)===1,'the last-seen moment breaks across '+lines(moment)+' lines');
"#));
}

#[test]
fn b18_the_heads_failure_keeps_its_cross_beside_its_sentence() {
    draw("B-18", (1180, 760), r#"
import {theFailureShape, A_COLLAPSED_ROW} from './the-failure-shape.js';
import {theCountdown} from './the-underway-shape.js';
host.style.display='none';
const machine=document.createElement('div');machine.id='machineview';machine.style.width='966px';document.body.prepend(machine);
const head=document.createElement('div');head.className='mhead';machine.append(head);
const note=document.createElement('p');note.className='mconnectnote';head.append(note);
note.append(theFailureShape({sentence:'Could not reconnect.',kind:'connect',controls:[{is:'cross',label:'Clear'}],room:A_COLLAPSED_ROW}));
note.append(theCountdown(0,{in:'retrying in',now:'retrying now',unit:'s'}));
const said=note.querySelector('.failure-said b'), cross=note.querySelector('.failure-clear'), count=note.querySelector(':scope > .sub');
check(box(cross).left-box(said).right<40,'the cross sits '+Math.round(box(cross).left-box(said).right)+' pixels from its sentence');
check(getComputedStyle(count).color!==getComputedStyle(note).color,'the countdown takes the failure colour');
"#);
}

/// The SSH keys section, drawn by `web/keys.js` in a pane of the given width.
const THE_KEYS: &str = r#"
const keyWords={keyScope:'Only keys you create or add here are available to Smoozy.',
    remove:'Remove from Smoozy',removeOnHover:'The key files stay on your computer.'};
const theKeys=(width,said)=>{
    host.style.display='none';
    const view=document.createElement('section');view.className='ky-section';
    view.style.width=width+'px';document.body.prepend(view);
    let ask;
    window.__TAURI__.core.invoke=(command,args)=>{
        if(command==='the_keys_screen') ask=args.ask;
        return Promise.resolve(null);
    };
    keys.mountSshKeysSection(view).itIsCurrentNow();
    tell('keys:the-screen',{ask,...keyWords,sshKeysHeading:'SSH keys',chooseAKey:'Add existing key…',newKey:'New key…',noSshKeysYet:'No SSH keys yet',whatGoesToAProvider:'Copy a public key and paste it at your provider.',rowCount:'0',...said});
    return view;
};
const checkKeyScope=view=>{
    const scope=view.querySelector('.ky-scope'), fold=view.querySelector('.as-fold');
    check(scope.textContent===keyWords.keyScope,'missing key guidance');
    check(box(scope).height>0&&box(scope).top>=box(view.querySelector('.as-head')).bottom&&box(scope).bottom<=box(view.querySelector('.ky-list')).top,'key guidance is out of place');
    check(scope.scrollWidth<=scope.clientWidth,'key guidance overflows');
    fold.click();
    check(!scope.getClientRects().length,'key guidance is visible when folded');
    fold.click();
    check(box(scope).height>0,'key guidance disappeared on reopening');
};
"#;

#[test]
fn b26_the_ssh_keys_header_keeps_its_buttons_on_one_line() {
    // The All servers redesign (2026-12-06): the head is the shared
    // section heading — the fold arrow and name, and the square +.
    draw("B-26", (681, 760), &format!("{THE_KEYS}{}", r#"
const view=theKeys(629,{});
const head=view.querySelector('.as-head');
check(lines(head.querySelector('.as-name'))===1,'the heading wraps');
for (const b of head.querySelectorAll('button')) check(box(b).height<=32,'the header button '+b.className+' is '+box(b).height+' high');
check(box(head).right<=629+1 && head.scrollWidth<=head.clientWidth+1,'the header runs past the pane');
const plus=head.querySelector('.as-plus');
check(Math.abs(box(plus).width-box(plus).height)<1,'the + is not square');
function lines(element){const range=document.createRange();range.selectNodeContents(element);return new Set([...range.getClientRects()].filter(r=>r.width>0).map(r=>Math.round(r.top))).size;}
"#));
}

#[test]
fn b28_an_empty_ssh_keys_section_says_so() {
    // The All servers redesign (2026-12-06): the empty section's sentence,
    // and no note under an empty list.
    draw("B-28", (1180, 760), &format!("{THE_KEYS}{}", r#"
const view=theKeys(966,{noSshKeysYetSentence:'No SSH keys yet.',makeOneForEachProvider:'Make one for each provider you rent from.'});
checkKeyScope(view);
const list=view.querySelector('.ky-list'), foot=view.querySelector('.svfoot');
check(list.textContent.trim()==='No SSH keys yet. Make one for each provider you rent from.','the empty list reads '+JSON.stringify(list.textContent.trim()));
check(foot.hidden,'the note shows under an empty list');
check(getComputedStyle(list.querySelector('.ky-none')).textAlign!=='center','the empty sentence is centred');
"#));
}

/// `Keys` W10 to `Keys` W12. The menu and both shortcuts request the same server check.
#[test]
fn key_removal_asks_only_for_matching_or_unread_servers() {
    draw("AS-KEY-REMOVE", (740, 560), &format!("{THE_KEYS}{}", r#"
const view=theKeys(688,{
  rowCount:'2',keyDetails:'Details',moreKeyActions:'More actions',
  row0Identity:'a',row0Name:'Studio',row0UsedByCount:'0',
  row1Identity:'b',row1Name:'Backup',row1UsedByCount:'0'
});
const [studio,backup]=view.querySelectorAll('.ky-line');
const calls=[];
window.__TAURI__.core.invoke=(command,args)=>{calls.push([command,args.row]);return Promise.resolve(null);};
const expectCall=(name,id)=>{
  check(JSON.stringify(calls)===JSON.stringify([[name,id]]),'expected only '+name+' for '+id+', got '+JSON.stringify(calls));
  calls.length=0;
};
const shortcut=key=>{
  const summary=backup.querySelector('summary');
  summary.focus();
  const press=new KeyboardEvent('keydown',{key,bubbles:true,cancelable:true});
  summary.dispatchEvent(press);
  check(press.defaultPrevented,key+' was not handled');
  expectCall('what_taking_a_key_away_costs','b');
};
const dialog=()=>view.querySelector('.modal:not([hidden])');
const warn={answer:'taking-a-key-away',row:'b',itAsks:'yes',heading:'Remove this key from Smoozy?',cancel:'Cancel',theControl:keyWords.remove};
shortcut('Delete');
const used={theyConnectWithIt:'These servers will need a key to reconnect.',openConnectionsContinue:'Open connections will stay open.'};
tell('keys:an-answer',{...warn,...used,usedByCount:'2',usedBy0:'Night box',usedBy1:'Day box'});
for(const text of [warn.heading,used.theyConnectWithIt,'Night box','Day box',used.openConnectionsContinue]) {
  check(dialog().innerText.includes(text),'missing from the warning: '+text);
}
dialog().querySelector('.mact .quiet').click();
check(!dialog()&&!calls.length,'cancelling removed a key or left the dialog open');
shortcut('Backspace');
const unread='Could not check which servers use this key.';
tell('keys:an-answer',{...warn,usedByCount:'0',couldNotCheckTheSavedServers:unread});
check(!calls.length&&dialog().innerText.includes(unread)&&!dialog().innerText.includes('Night box'),'failed server check did not replace the previous warning');
const confirm=dialog().querySelector('.mact button:not(.quiet):not([hidden])');
check(confirm.textContent===warn.theControl&&confirm.classList.contains('danger'),'the removal is not red, so Return would press it');
confirm.click();
expectCall('a_key_is_taken_away','b');
tell('keys:an-answer',{answer:'taken-away',row:'b'});
check(!dialog(),'the confirmation stayed open after removal');
studio.querySelector('summary').click();
await new Promise(done=>setTimeout(done,30));
const menu=studio.querySelector('.ky-tile-menu');
check([...menu.querySelectorAll('button:not([hidden])')].map(b=>b.textContent).join('|')==='Details|Remove from Smoozy','unexpected key actions');
menu.querySelector('.ky-go').click();
expectCall('what_taking_a_key_away_costs','a');
tell('keys:an-answer',{answer:'taking-a-key-away',row:'a',itAsks:'no',usedByCount:'0'});
expectCall('a_key_is_taken_away','a');
check(!dialog(),'unused key asked for confirmation');
const theKeyWasNotRemoved='The key was not removed.', thePassphraseWasNotCleared='The saved passphrase was not cleared.';
for (const failures of [{theKeyWasNotRemoved},{thePassphraseWasNotCleared},{theKeyWasNotRemoved,thePassphraseWasNotCleared}]) {
  tell('keys:an-answer',{answer:'taken-away',row:'a',...failures,done:'Done'});
  const lines=[...dialog().querySelectorAll('.mwarn')].map(line=>line.textContent);
  check(JSON.stringify(lines)===JSON.stringify(Object.values(failures))&&!dialog().innerText.includes(unread),'missing or stale removal warnings: '+JSON.stringify(lines));
  const buttons=dialog().querySelectorAll('.mact button:not([hidden])');
  check(buttons.length===1&&buttons[0].textContent==='Done','the warning still offers removal');
  buttons[0].click();
  check(!dialog(),'Done left the warning open');
}
"#));
}

/// **The All servers redesign (2026-12-06): one grid for both lists.** A
/// server row and a key line, as the two pages draw them, share every
/// column's start and the ⋯, at the opening size and at the 740 minimum.
fn the_two_lists_share_one_grid_at(window: (u32, u32), marks: &str, finding: &str) {
    let script = format!("{THE_KEYS}{}", r#"
const shell=app('MARKS');
const cat=document.createElement('div');cat.className='sv-catalogue';shell.append(cat);
const servers=document.createElement('section');servers.className='as-sec sv-sec';cat.append(servers);
const list=document.createElement('div');list.className='svlist';servers.append(list);
const r=document.createElement('div');r.className='svrow';list.append(r);
r.innerHTML='<span class="svmain"><span class="svname"><span class="badge b1"></span><span class="svrow-name">Night box</span></span></span><span class="svwork"><b>Rendering</b> kitchen_final</span><span class="svhw">8 × RTX PRO 6000</span><span class="svacts"><button type="button" class="cbtn live"><span class="cdot"></span>Connected</button><button type="button" class="more svmore">⋯</button></span>';
const view=theKeys(100,{rowCount:'1',row0Identity:'k',row0Name:'Studio',row0Fingerprint:'SHA256:o1P3H2DkqYt4',row0Path:'/k',row0UsedByCount:'0',notUsedYet:'Not used yet',addServerWithKey:'Add server',copyPublicKey:'Copy public key',moreKeyActions:'More actions'});
view.style.width='';cat.append(view);
checkKeyScope(view);
const key=view.querySelector('.ky-line');
check(!!key,'the key is not drawn as a line');
if (key) {
 const at=(e)=>Math.round(box(e).left);
 check(at(r.querySelector('.svwork'))===at(key.querySelector('.ky-count')),'the second columns start apart');
 check(at(r.querySelector('.svhw'))===at(key.querySelector('.ky-fpcell')),'the third columns start apart');
 check(at(r.querySelector('.svmore'))===at(key.querySelector('.ky-more summary'))||Math.abs(box(r.querySelector('.svmore')).right-box(key.querySelector('.ky-more summary')).right)<1.5,'the ⋯ do not line up');
 check(Math.abs(at(r.querySelector('.cbtn'))-at(key.querySelector('.ky-addcell')))<1,'the button columns start apart');
 for (const e of [...cat.querySelectorAll('.svrow *, .ky-line *')]) if (e.getClientRects().length) check(box(e).right<=box(cat).right+0.5,'leaves the pane: '+e.className);
}
"#.replace("MARKS", marks));
    draw(finding, window, &script);
}

#[test]
fn the_two_lists_share_one_grid_at_the_opening_size() {
    the_two_lists_share_one_grid_at((1180, 700), "", "AS-1180");
}

#[test]
fn the_two_lists_share_one_grid_at_the_minimum() {
    the_two_lists_share_one_grid_at((688, 700), "s1 s2 s3 s4", "AS-740");
}

/// **Fresh test copy note 4 (2026-12-06)**: clicking a key's ⋯ opens its menu
/// floating over the viewport rather than inside a scrolling `.ky-list`, stays
/// inside the window, and shifts nothing to its left.
#[test]
fn a_keys_more_menu_floats_without_clipping_or_shifting() {
    let script = format!("{THE_KEYS}{}", r#"
const shell=app('');
const cat=document.createElement('div');cat.className='sv-catalogue';shell.append(cat);
const view=theKeys(100,{
  rowCount:'2',
  row0Identity:'k0',row0Name:'Studio',row0Fingerprint:'SHA256:o1P3H2DkqYt4',row0Path:'/k0',row0UsedByCount:'0',
  row1Identity:'k1',row1Name:'Farm',row1Fingerprint:'SHA256:cW72w8cN9xY2',row1Path:'/k1',row1UsedByCount:'0',
  notUsedYet:'Not used yet',addServerWithKey:'Add server',copyPublicKey:'Copy public key',moreKeyActions:'More actions',keyDetails:'Details'
});
view.style.width='';cat.append(view);
const list=view.querySelector('.ky-list');
const rows=[...view.querySelectorAll('.ky-line')];
const last=rows[1];
const before=['.ky-namecell','.ky-count','.ky-fpcell','.ky-addcell','.ky-more summary'].map(sel=>box(last.querySelector(sel)).left);
const more=last.querySelector('.ky-more');
const summary=more.querySelector('summary');
summary.click();
await new Promise(r=>setTimeout(r,30));
check(more.open,'clicking the key ⋯ did not open its menu');
check(getComputedStyle(list).overflowY==='visible','ky-list still clips inside All servers: '+getComputedStyle(list).overflowY);
const menu=more.querySelector('.ky-tile-menu');
check(getComputedStyle(menu).position==='fixed','key menu is not fixed over the viewport: '+getComputedStyle(menu).position);
const mr=box(menu);
check(mr.width>0&&mr.height>0,'key menu has no size');
check(mr.left>=0&&mr.top>=0&&mr.right<=window.innerWidth+0.5&&mr.bottom<=window.innerHeight+0.5,'key menu leaves the viewport: '+JSON.stringify({left:mr.left,top:mr.top,right:mr.right,bottom:mr.bottom,w:window.innerWidth,h:window.innerHeight}));
const after=['.ky-namecell','.ky-count','.ky-fpcell','.ky-addcell','.ky-more summary'].map(sel=>box(last.querySelector(sel)).left);
for (let i=0;i<before.length;i++) check(Math.abs(before[i]-after[i])<0.5,'opening key ⋯ shifted column '+i+' from '+before[i]+' to '+after[i]);
"#);
    draw_with_scrollbars("AS-KEY-MENU", (1180, 420), &[], &script);
}

/// **Unusable SSH key rows (2026-12-06, Creator-approved Option B):** a missing
/// or broken key keeps its one-line shape, placing its failure reason in
/// column 3 in place of the short fingerprint and **Locate…** in the button
/// column, aligned with **Add server** above it. Checked at 1180 and 740.
fn an_unusable_key_row_uses_option_b_at(window: (u32, u32), marks: &str, finding: &str) {
    let script = format!("{THE_KEYS}{}", r#"
const shell=app('MARKS');
const cat=document.createElement('div');cat.className='sv-catalogue';shell.append(cat);
let ask;
const view=document.createElement('section');view.className='ky-section';cat.append(view);
host.style.display='none';
window.__TAURI__.core.invoke=(command,args)=>{
  if(command==='the_keys_screen') ask=args.ask;
  return Promise.resolve(null);
};
keys.mountSshKeysSection(view).itIsCurrentNow();
tell('keys:the-screen',{
  ask,...keyWords,sshKeysHeading:'SSH keys',chooseAKey:'Add existing key…',newKey:'New key…',noSshKeysYet:'No SSH keys yet',
  whatGoesToAProvider:'Copy a public key and paste it at your provider.',
  rowCount:'3',
  row0Identity:'k0',row0Name:'Studio',row0Fingerprint:'SHA256:o1P3H2DkqYt4',row0Path:'/k0',row0UsedByCount:'1',row0UsedByCountSaid:'1 server',
  row1Identity:'k1',row1Name:'HS Norway',row1Fingerprint:'SHA256:pfr5Zgxb1111',row1Path:'/k1',row1UsedByCount:'0',
  row2Identity:'k2',row2Name:'vast',row2Fingerprint:'SHA256:XBQQtJA92222',row2Path:'/k2',row2UsedByCount:'0',
  notUsedYet:'Not used yet',addServerWithKey:'Add server',chooseItsNewLocation:'Locate…',copyPublicKey:'Copy public key',moreKeyActions:'More actions',keyDetails:'Details'
});
tell('keys:a-verdict',{ask,row:'k0',verdict:'usable',thePublicHalfIsBesideIt:'yes'});
tell('keys:a-verdict',{ask,row:'k1',verdict:'unusable',whatIsWrong:'File not found.',thePublicHalfIsBesideIt:'no'});
tell('keys:a-verdict',{ask,row:'k2',verdict:'unusable',whatIsWrong:'Permissions too open.',andWhatToDo:'Make the file readable only by you.',thePublicHalfIsBesideIt:'no'});
const rows=[...view.querySelectorAll('.ky-line')];
const [usable, missing, perm]=rows;
const addBtn=usable.querySelector('.ky-addcell .ky-tile-add:not(.ky-locate)');
const loc1=missing.querySelector('.ky-locate'), loc2=perm.querySelector('.ky-locate');
check(!addBtn.hidden&&!loc1.hidden&&!loc2.hidden,'Locate… is not shown in the button column on unusable rows');
check(Math.abs(box(addBtn).left-box(loc1).left)<1&&Math.abs(box(addBtn).width-box(loc1).width)<1,'Locate… does not line up with Add server');
check(getComputedStyle(missing.querySelector('.ky-fp')).display==='none','short fingerprint still shows on an unusable key row');
const err1=missing.querySelector('.ky-fpcell .ky-failure');
check(!!err1&&Math.abs(box(err1).left-box(usable.querySelector('.ky-fpcell')).left)<1,'failure reason does not start at column 3');
check(missing.querySelector('.ky-under').hidden,'unusable row still opens a second grid row under the line');
check(Math.abs(box(usable).height-box(missing).height)<2,'File not found row is taller than a usable row: '+box(missing).height+' vs '+box(usable).height);
const sec=perm.querySelector('.ky-fpcell .failure-second');
check(!!sec&&Math.abs(box(sec).left-box(perm.querySelector('.ky-fpcell')).left)<1,'second sentence is not aligned under column 3');
for (const e of [...view.querySelectorAll('.ky-line *')]) if (e.getClientRects().length) check(box(e).right<=box(cat).right+0.5,'leaves the pane: '+e.className);
"#.replace("MARKS", marks));
    draw(finding, window, &script);
}

#[test]
fn an_unusable_key_row_uses_option_b_at_opening_size() {
    an_unusable_key_row_uses_option_b_at((1180, 700), "", "AS-KEY-ERR-1180");
}

#[test]
fn an_unusable_key_row_uses_option_b_at_minimum_size() {
    an_unusable_key_row_uses_option_b_at((688, 700), "s1 s2 s3 s4", "AS-KEY-ERR-740");
}

#[test]
fn c04_a_three_figure_paste_count_leaves_the_icon_readable() {
    draw("C-04", (1280, 720), r#"
const bar=document.createElement('div');bar.className='ftools';host.prepend(bar);
const paste=document.createElement('button');paste.type='button';paste.className='ib';bar.append(paste);
paste.innerHTML='<svg viewBox="0 0 16 16" aria-hidden="true" fill="currentColor"><rect x="2" y="2" width="12" height="12"></rect></svg><span class="pb">128</span>';
const divider=document.createElement('span');divider.className='tdiv';bar.append(divider);
const icon=paste.querySelector('svg'), count=paste.querySelector('.pb');
const covered=Math.max(0,box(icon).right-Math.max(box(count).left,box(icon).left));
check(covered<=box(icon).width*0.4,'the count covers '+Math.round(covered)+' of the icon\'s '+box(icon).width+' pixels');
"#);
}

#[test]
fn c12_the_staging_folders_kind_reads_whole() {
    draw("C-12", (1280, 760), r#"
const entry=files.aRow({...row('.smoozy-staging'),icon:'folder',kind:'Smoozy staging folder'});list.append(entry);
const kind=entry.querySelector('.fmeta.kind');
check(kind && kind.scrollWidth<=kind.clientWidth+1,'the kind is cut: '+(kind&&kind.scrollWidth)+' in '+(kind&&kind.clientWidth));
"#);
}

/// **The login's home folder carries a house**, drawn by `web/files.js` —
/// `Design/File Browser § The list` (the Creator, 2026-11-11). The browser at
/// `/home`: the row `ubuntu` is the home, `smoozy` is not. The house replaces
/// the folder icon, grey like it, and the row says *Home folder* on hover.
const THE_HOUSE: &str = r#"
const crumbs=document.createElement('div');crumbs.className='crumbs';host.prepend(crumbs);files.arrangeTheCrumbs(crumbs);
host.style.display='flex';host.style.flexDirection='column';list.style.height='auto';list.style.flex='1';
const bytes=(text)=>Array.from(new TextEncoder().encode(text));
const part=(folder,shown,here,home)=>({folder:{shown:folder,bytes:bytes(folder)},shown,said:shown?null:'Server',here,home});
const folderRow=(name,home)=>({...row(name),path:{shown:'/home/'+name,bytes:bytes('/home/'+name)},icon:'folder',kind:'Folder',size:null,changed:'1762900000',home});
const isAHouse=(icon)=>Boolean(icon&&icon.querySelector('path')&&icon.querySelector('path').getAttribute('d').startsWith('M7.4 2 1.6 7.1'));
"#;

#[test]
fn the_home_folders_row_carries_a_house_and_says_so_on_hover() {
    draw("home row", (1000, 260), &format!("{THE_HOUSE}{}", r#"
files.theCrumbsAreDrawn({path:[part('/','',false,null),part('/home','home',true,null)]});
const home=files.aRow(folderRow('ubuntu','Home folder')), other=files.aRow(folderRow('smoozy',null));
list.append(home,other);
const house=home.querySelector('.fic'), folder=other.querySelector('.fic');
check(isAHouse(house),'the home folder has no house');
check(!isAHouse(folder),'another folder has a house');
check(house&&house.classList.contains('folder')&&getComputedStyle(house).color===getComputedStyle(folder).color,'the house is not the folder icon\'s grey');
check(house&&Math.abs(box(house).width-16)<0.5&&Math.abs(box(house).left-box(folder).left)<0.5,'the house does not sit where the folder icon sits');
check(home.title==='Home folder','the row does not say Home folder on hover: '+home.title);
const name=home.querySelector('.fname'); name.dispatchEvent(new Event('mouseenter'));
check(name.title==='Home folder','the name does not say Home folder on hover: '+name.title);
check(!other.title,'another folder says something on hover: '+other.title);
check(home.querySelector('.kind').textContent==='Folder','the kind changed');
"#));
}

/// **The home folder's row also says *Home folder*, in grey after its name** —
/// `Design/File Browser § The list`, added 2026-11-13 (the Creator's notes on
/// the test copy of 2026-11-12, note 0: a folder called `home` beside the
/// login's home). Files at `/`: `home` is a plain folder, `root` the login's
/// home. The words sit on the name's line, after it, in the quiet grey; a long
/// name shortens and the words stay whole; no other row has them.
#[test]
fn the_home_folders_row_says_home_folder_in_grey_after_its_name() {
    draw("home words", (1000, 260), &format!("{THE_HOUSE}{}", r#"
files.theCrumbsAreDrawn({path:[part('/','',true,null)]});
const at=(name,home)=>({...folderRow(name,home),path:{shown:'/'+name,bytes:bytes('/'+name)}});
const plain=files.aRow(at('home',null)), home=files.aRow(at('root','Home folder'));
const long=files.aRow(at('a_login_with_a_very_long_name_that_cannot_fit_in_the_name_column_at_all','Home folder'));
list.append(plain,home,long);
const words=home.querySelector('.fhome'), text=home.querySelector('.fname-text');
check(words&&words.textContent==='Home folder','the home folder\'s row does not say Home folder: '+(words&&words.textContent));
check(!plain.querySelector('.fhome'),'the folder called home says Home folder');
// *On its line*: the words' middle is inside the name's line, whatever the
// face. Their tops differ by the two sizes' ascents, which is 3 pixels in
// Windows' faces (hosted run 43746222478) and less in the Mac's.
const middle=words&&(box(words).top+box(words).bottom)/2;
check(words&&text&&box(words).left>=box(text).right&&middle>box(text).top&&middle<box(text).bottom,'the words are not after the name on its line: '+(words&&text?[box(text).right,box(words).left,box(text).top,box(text).bottom,box(words).top,box(words).bottom].join(', '):'missing'));
check(words&&getComputedStyle(words).color===getComputedStyle(home.querySelector('.kind')).color,'the words are not the quiet grey: '+(words&&getComputedStyle(words).color));
const longWords=long.querySelector('.fhome'), longName=long.querySelector('.fname');
check(longWords&&box(longWords).right<=box(longName).right+0.5&&longWords.scrollWidth<=longWords.clientWidth+0.5,'a long name pushes the words out of the name column');
check(home.querySelector('.kind').textContent==='Folder','the kind changed');
"#));
}

/// **Connected keeps its width when it reads *Disconnect*, and *Disconnect* is
/// red** — `Design/Servers`, the server pane's heading, added 2026-11-13 (the
/// Creator's notes on the test copy of 2026-11-12, note 7). The real
/// `servers.js` control in the heading's `.mtop`, beside the server's name:
/// under the pointer and with focus it reads *Disconnect*, its width and the
/// name beside it stay where they were, and its text, border and dot take the
/// red the Queue's *Stop* takes (`.mini.danger`). Off the pointer it is green
/// again. *Connect* uses the same group and keeps its label on hover.
#[test]
fn connected_keeps_its_width_and_reads_disconnect_in_red() {
    draw("connect hover", (720, 140), r#"
import * as sv from './servers.js';
host.style.display='none';
const head=document.createElement('div');head.className='mtop';head.style.cssText='width:600px;padding:12px';document.body.prepend(head);
const name=document.createElement('h1');name.textContent='vast 5080';head.append(name);
const row=(label,act,hover)=>({server:'s1',the_connection:{label,act,on_hover:hover,unavailable:false}});
const control=sv.theConnectControl(row('Connected','disconnect','Disconnect'));
head.append(control);
const stop=document.createElement('button');stop.className='mini danger';stop.textContent='Stop';document.body.append(stop);
const before=box(control).width, nameAt=box(name).left;
control.dispatchEvent(new Event('mouseenter'));
check(control.textContent.includes('Disconnect')&&!/Connected(?!.*Disconnect)/.test(control.innerText),'it does not read Disconnect under the pointer: '+control.innerText);
check(Math.abs(box(control).width-before)<0.5,'the width changed from '+before+' to '+box(control).width);
check(Math.abs(box(name).left-nameAt)<0.5,'the name beside it moved');
const red=getComputedStyle(stop).color;
check(getComputedStyle(control).color===red,'Disconnect is not the red of Stop: '+getComputedStyle(control).color+' against '+red);
check(getComputedStyle(control).borderTopColor===red,'its border is not red: '+getComputedStyle(control).borderTopColor);
check(getComputedStyle(control.querySelector('.cdot')).backgroundColor===red,'its dot is not red');
control.dispatchEvent(new Event('mouseleave'));
check(control.innerText.trim()==='Connected'&&getComputedStyle(control).color!==red,'it does not come back to Connected in green');
check(Math.abs(box(control).width-before)<0.5,'the width changed coming back');
control.dispatchEvent(new Event('focus'));
check(getComputedStyle(control).color===red&&Math.abs(box(control).width-before)<0.5,'with focus it is not the same red Disconnect at the same width');
control.dispatchEvent(new Event('blur'));
const connect=sv.theConnectControl(row('Connect','connect',null));
head.append(connect);
connect.dispatchEvent(new Event('mouseenter'));
check(connect.innerText.trim()==='Connect','an idle Connect shows another state');
checkConnectCentre(connect,'Connect');
"#);
}

/// **A server Smoozy is restarting is amber and says how long it has waited**
/// — `Design/Servers § A row`. The reading of 2026-12-22, rows 2 and 3: the
/// control took the red of something broken over its amber, and the row said
/// *Restarting* alone. A server that needs a new key keeps the red.
#[test]
fn a_restarting_server_is_amber_and_says_how_long_it_has_waited() {
    draw("restarting", (720, 140), r#"
import * as sv from './servers.js';
host.style.display='none';
const at=document.createElement('div');at.className='mtop';at.style.cssText='width:600px;padding:12px';document.body.prepend(at);
const control=(label,back,unavailable)=>{const made=sv.theConnectControl({server:'s1',the_connection:{label,act:'disconnect',unavailable},the_connection_is_coming_back:back});at.append(made);return made;};
const restarting=control('Restarting',true,true), repairing=control('Reconnecting…',true,false), keyless=control('Connect',false,true);
const look=one=>{const s=getComputedStyle(one);return [s.color,s.borderTopColor,s.backgroundColor,s.opacity].join(' ');};
check(look(restarting)===look(repairing),'Restarting is not the amber of a repair: '+look(restarting)+' against '+look(repairing));
check(look(restarting)!==look(keyless),'Restarting looks like a server that needs a new key');
check(restarting.disabled,'Restarting can be pressed');
const row=(seconds)=>({server:'s1',the_work:[{lead:'Restarting',values:[],rest:null}],the_restart_wait:{so_far_in_seconds:String(seconds),waiting:'waiting',so_far:'so far',minutes:'m',seconds:'s'}});
const said=seconds=>{const drawn=sv.theWorkColumn(row(seconds));at.append(drawn);return drawn.textContent.replace(/\u00a0/g,' ');};
check(said(40)==='Restarting · waiting 40s so far','the row reads: '+said(40));
check(said(65)==='Restarting · waiting 1m 05s so far','the row reads: '+said(65));
"#);
}

/// **A box's button that removes, throws away or stops is red, and Return
/// never presses it** — `Design/Design values` (`--bad-solid`) and `Design/
/// Whole app § Keyboard shortcuts`. The reading of 2026-12-22, row 4, and the
/// boxes it led to. **The key's box has the same check in its own test**,
/// `key_removal_asks_only_for_matching_or_unread_servers`.
#[test]
fn every_box_that_removes_or_stops_asks_with_a_red_button_return_never_presses() {
    draw_keeping("red-buttons", (740, 560), &["transfers.js"], r#"
import * as sv from './servers.js';
import * as su from './set-up.js';
import * as tr from './transfers.js';
import * as q from './the-queue.js';
import './the-return-key.js';
const calls=[];
window.__TAURI__.core.invoke=(command)=>{calls.push(command);
  if(command==='the_stop_box') return Promise.resolve({is:'the-box',heading:'Stop this upload?',bullets:[],keep:'Keep uploading',stop_it:'Stop'});
  return Promise.resolve(null);};
const place=()=>{const at=document.createElement('div');at.style.cssText='position:absolute;inset:0';document.body.prepend(at);return at;};
const theBox=(label,name)=>{
  const button=[...document.querySelectorAll('.mbox button')].find(one=>one.textContent===label&&one.getClientRects().length);
  if(!button){check(false,name+': no '+label);return;}
  const box=button.closest('.mbox');
  check(button.classList.contains('danger'),name+': '+label+' is not red');
  calls.length=0;
  box.tabIndex=-1; box.focus();
  box.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true}));
  check(!calls.length,name+': Return pressed '+label+': '+calls);
  box.closest('.modal').remove();
};
const servers=place(); screen('servers').itIsDrawn(servers);
sv.theStopAndClearEndingIsShown('s1',[{which:'none',lead:'Nothing.',rest:'Nothing was changed.'}],'none','RunPod 4090',{stoppingWorkOn:'Stopping jobs on',tryAgain:'Retry',removeAnyway:'Remove anyway'});
theBox('Remove anyway','stop and clear');
await tr.theStopBoxIsOpened('r1');
theBox('Stop','a transfer');
const setUp=place(); (window.__tabs||[]).find(one=>one.tab==='set-up').itIsDrawn(setUp);
for(const [title,label] of [['An older Smoozy on this server has a job','Discard that job and set up'],['This server is busy','Set up anyway'],['Another Smoozy set up this server','Replace']]){
  su.theWorkWarningIsDrawn({title,said:'It is lost.',the_live_jobs:[],not_now:'Not now',go_ahead:label,it_is_red:true},'s1','x');
  theBox(label,title);
}
const queue=place();
q.theBoxIsDrawn(queue,{boxWhich:'dismiss',boxHeadCount:'0',boxSaidCount:'0',boxKeep:'Keep the notice',boxGoCount:'1',boxGo0:'Dismiss',boxGrave:'yes',boxGoAct:'x'});
const dismiss=queue.querySelector('.btn:not(.quiet)');
check(dismiss.classList.contains('danger'),'the queue notice is not red');
"#);
}

/// **An install's press is on *Install Blender…* while the server is read, and
/// the unpack tool's box answers it** — `Design/Server Setup § A long step` and
/// `Design/Whole app § Anything that isn't instant shows that it's underway`.
/// Until 2026-12-23 nothing opened the box.
#[test]
fn an_installs_press_is_marked_until_the_unpack_tools_box_answers_it() {
    draw("unpack-tool-box", (740, 560), r#"
import * as su from './set-up.js';
const acts=[];
const words=text=>({lead:text,values:[],rest:null});
const answer={server:'s1',this_server:'This server',blender:'Blender',read_from_the_server:'read from the server',
  the_card:{dot:'ok',state:'Ready to render',when:null,what_was_done:[],the_render_device:null,the_setup_fault:null,the_note:null,the_action:{name:'Set up again',loud:false,underway:false,act:'the-ready-action'},instead:null},
  the_table:{version:'Version',location:'Location',rows:[],instead:words('No Blender on this server.'),install:'Install Blender…',install_first:null}};
window.__TAURI__.core.invoke=(command,args)=>{
  if(command==='the_set_up_tab') return Promise.resolve(answer);
  if(command==='the_work_warning') return Promise.resolve({title:'This build needs the unpack tool first',said:'Jobs are running on this server.',the_live_jobs:[{job:'Kitchen',said:'rendering'}],not_now:'Not now',go_ahead:'Install anyway',it_is_red:false,goes_ahead_as:'install-after-the-warning'});
  if(command==='a_set_up_act_that_needs_a_connection') acts.push(args.act);
  return Promise.resolve(null);};
const at=document.createElement('div');at.style.cssText='position:absolute;inset:0;background:var(--panel)';document.body.prepend(at);
const tab=(window.__tabs||[]).find(one=>one.tab==='set-up'); tab.itIsDrawn(at); tab.itIsShowing('s1');
const settle=()=>new Promise(done=>setTimeout(done,30));
await settle();
const tell=said=>window.__told['set-up:the-answer'].forEach(one=>one({said:{server:'s1',...said}}));
const install=()=>at.querySelector('[data-install-blender]');
check(!!install(),'no Install Blender on the page');
tell({the_install_is_underway:'yes'});
check(install().classList.contains('uway'),'the press is not marked');
check(install().getAttribute('aria-label')==='Install Blender…','the marked control lost its name: '+install().getAttribute('aria-label'));
tell({the_work_warning_is_owed:'yes'}); await settle();
check(!install().classList.contains('uway')&&install().textContent==='Install Blender…','the mark stayed: '+install().textContent);
const go=[...document.querySelectorAll('.mbox button')].find(one=>one.textContent==='Install anyway');
check(!!go&&!go.classList.contains('danger'),'Install anyway is missing or red');
if(go) go.click();
check(acts.join()==='install-after-the-warning','the box asked for '+acts);
"#);
}

/// **A box that runs the full width of its panel has square corners** —
/// `Design/Whole app § Type and spacing`, added 2026-11-13 (the Creator's notes
/// on the test copy of 2026-11-12, note 6). Render Settings' panel as
/// `a-server.js` builds it, with the page's own stylesheets: the *File not
/// read* band and the box a failed read sits in each run edge to edge, and
/// each has square corners; a box with room around it keeps its round ones.
#[test]
fn a_box_that_runs_the_width_of_its_panel_has_square_corners() {
    draw("full width", (1000, 300), r#"
host.style.display='none';
const wrap=document.createElement('div');wrap.className='sheetwrap';wrap.dataset.panel='set';wrap.style.cssText='position:static;display:block;background:none';document.body.prepend(wrap);
const sheet=document.createElement('div');sheet.className='sheet';sheet.style.cssText='position:static;width:900px;height:auto';wrap.append(sheet);
const body=document.createElement('div');body.className='suscroll';sheet.append(body);
const band=document.createElement('p');band.className='noread';band.innerHTML='<b>File not checked yet.</b> Values are the file’s until changed.';body.append(band);
const failed=document.createElement('div');failed.className='qfail failure';failed.textContent='Could not reach the server.';body.append(failed);
const room=document.createElement('div');room.style.cssText='padding:20px';const kept=document.createElement('p');kept.className='noread';kept.textContent='A box with room around it.';room.append(kept);body.append(room);
for (const [one,name] of [[band,'the File not checked yet band'],[failed,'the failed read\'s box']]) {
  check(Math.abs(box(one).left-box(body).left)<=3&&Math.abs(box(body).right-box(one).right)<=3,name+' does not run the panel\'s width');
  check(getComputedStyle(one).borderTopLeftRadius==='0px'&&getComputedStyle(one).borderBottomRightRadius==='0px',name+' has round corners: '+getComputedStyle(one).borderTopLeftRadius);
}
check(getComputedStyle(kept).borderTopLeftRadius!=='0px','a box with room around it lost its round corners');
"#);
}

/// **A failure's box keeps its cross at the top right, and is no bigger than
/// its words** — `Design/Whole app § The failure shape` and `Design/Render
/// Settings § When the read gives nothing`, both changed 2026-11-13 (the
/// Creator's note 4 on the test copy of 2026-11-12: *"the message's box is too
/// big … the closing cross is in the bottom corner, which is just bonkers"*).
/// The real `the-failure-shape.js` and stylesheets, in Render Settings' panel
/// as `a-server.js` builds it: the read's failure with its second sentence, and
/// one with the raw text beside it, as the dependency check's are.
#[test]
fn a_failures_box_keeps_its_cross_at_the_top_right_and_is_no_bigger_than_its_words() {
    draw("failure box", (1000, 320), r#"
import {theFailureShape, EXPANDED} from './the-failure-shape.js';
host.style.display='none';
const wrap=document.createElement('div');wrap.className='sheetwrap';wrap.dataset.panel='set';wrap.style.cssText='position:static;display:block;background:none';document.body.prepend(wrap);
const sheet=document.createElement('div');sheet.className='sheet';sheet.style.cssText='position:static;width:900px;height:auto';wrap.append(sheet);
const body=document.createElement('div');body.className='suscroll';sheet.append(body);
const read=theFailureShape({sentence:'Could not reach the server.',whatToDoAboutIt:'Read the file again.',kind:'condition',controls:[{is:'cross',label:'Dismiss',act:''}],room:EXPANDED});
body.append(read);
const words=theFailureShape({sentence:'Reading the file did not finish.',kind:'condition',controls:[{is:'raw-text',label:'Blender output',act:'the-raw-text'},{is:'cross',label:'Dismiss',act:''}],room:EXPANDED});
body.append(words);
for (const [shape,name] of [[read,'the read\'s failure'],[words,'the failure with Blender output']]) {
  const cross=shape.querySelector('.failure-clear'), said=shape.querySelector('.failure-said');
  check(cross,name+' has no cross');
  if(!cross) continue;
  check(!cross.closest('.failure-acts'),name+': the cross sits in the row of controls');
  check(box(cross).top-box(shape).top<16,name+': the cross sits '+Math.round(box(cross).top-box(shape).top)+' pixels below the box\'s top');
  check(box(shape).right-box(cross).right<20,name+': the cross sits '+Math.round(box(shape).right-box(cross).right)+' pixels from the box\'s right');
  check(Math.abs(box(cross).top-box(said).top)<6,name+': the cross is not on the first line');
}
const lines=[...read.children].reduce((sum,one)=>sum+box(one).height,0);
check(!read.querySelector('.failure-acts'),'the read\'s failure keeps an empty row of controls');
check(box(read).height<=lines+8*(read.children.length-1)+2*9+2+1,'the read\'s failure is '+Math.round(box(read).height)+' pixels high for '+Math.round(lines)+' pixels of words');
"#);
}

/// **A dependency upload names the file it checked, whatever its length** —
/// `Design/Transfers § The dependency check's own transfers`, added
/// 2026-11-13 (the Creator's notes on the test copy of 2026-11-12, note 12:
/// the row read *For …*, *"Dependencies for what?.."*). The real
/// `transfers.js` row, finished and on one line, at the width of the
/// Creator's window and at a narrow one, with a long `.blend` name: *For*
/// shows whole, the link shows the name's start, and where it is cut it is cut
/// inside the link, never away whole.
#[test]
fn a_dependency_upload_names_the_file_it_checked() {
    for (finding, width) in [("dependency row", 925), ("dependency row narrow", 560)] {
        draw_keeping(finding, (width, 160), &["transfers.js"], r#"
import * as transfers from './transfers.js';
host.style.display='none';
const holder=document.createElement('div');holder.style.cssText='width:100%';document.body.prepend(holder);
const named='Garden Shed Light M1 - V_001 final lighting pass.blend';
const request={id:'r1',terminal:true,tag_class:'dep',arrow:'↑',tag:'Dependencies',
 name:{pieces:[{said:'For'},{value:named}]},name_leads:true,name_ends:false,
 show_in_files:{hover:'Show in Files',folder:[47,114,111,111,116],name:[1]},
 count:words('done'),ending_class:'e-ok',collapsed:true,
 where_it_goes:{pieces:[{said:'To'},{value:'vast 5080'},{said:'·'},{value:'/root/projects/kitchen-final-with-a-long-folder/'}]},
 badge:null,control:{label:'Open dependency check',act:'open-the-check'},also:null,
 started_label:'Started',started_at_millis:'1762988440000',bar:null,lines:[],files:[],server:'s1'};
const drawn=transfers.aRequest(request);holder.append(drawn);
const name=drawn.querySelector('.rqn'), lead=drawn.querySelector('.rqlead'), link=drawn.querySelector('.golink');
check(lead&&box(lead).width>10&&box(lead).right<=box(name).right+0.5,'For is not shown whole');
check(link&&box(link).width>=60,'the file\'s name shows '+(link?Math.round(box(link).width):0)+' pixels');
check(link&&box(link).left>=box(lead).right&&box(link).left<box(name).right,'the link starts outside the name');
check(link&&box(link).right<=box(name).right+0.5,'the link runs past the name, so it is cut away whole');
"#);
    }
}

/// **The house in the path**, before the home folder's name, with the browser
/// below it at `/home/ubuntu/kitchen`.
#[test]
fn the_home_folder_carries_a_house_in_the_path() {
    draw("home path", (1000, 260), &format!("{THE_HOUSE}{}", r#"
files.theCrumbsAreDrawn({path:[part('/','',false,null),part('/home','home',false,null),part('/home/ubuntu','ubuntu',false,'Home folder'),part('/home/ubuntu/kitchen','kitchen',true,null)]});
list.append(files.aRow({...row('kitchen_v14.blend'),saved_with:'5.3'}));
const steps=[...crumbs.children].filter(one=>one.tagName!=='SPAN'||one.classList.contains('here'));
const houses=[...crumbs.querySelectorAll('svg')];
check(houses.length===1&&isAHouse(houses[0]),'the path holds '+houses.length+' houses');
const step=houses[0]&&houses[0].parentElement;
check(step&&step.textContent==='ubuntu'&&step.firstChild===houses[0],'the house is not before the home folder\'s name');
check(step&&step.title==='Home folder','the home folder\'s part does not say Home folder on hover');
check(houses[0]&&box(houses[0]).top>=box(crumbs).top&&box(houses[0]).bottom<=box(crumbs).bottom,'the house sits outside the path bar');
check(houses[0]&&Math.abs((box(houses[0]).top+box(houses[0]).bottom)/2-(box(step).top+box(step).bottom)/2)<3,'the house is not level with its name');
check(steps.filter(one=>one.title).length===1,'another part says something on hover');
"#));
}

#[test]
fn c5_the_range_help_opens_inside_the_settings_it_scrolls_in() {
    draw_keeping("C5", (1280, 560), &["render-settings.js"], r#"
import * as rs from './render-settings.js';
host.style.display='none';
const cols=document.createElement('div');cols.style.cssText='height:265px;overflow-y:auto;position:relative;width:600px;padding:0 22px';document.body.prepend(cols);
const filler=document.createElement('div');filler.style.height='230px';cols.append(filler);
const line=document.createElement('div');cols.append(line);
const tip=rs.theTip({how_to_type_a_range:'How to type a range',the_range_forms:[{value:'1-240',said:'frames 1 to 240'},{value:'1,5,9',said:'only those frames'},{value:'1-240x10',said:'every tenth frame'},{value:'7',said:'frame 7 only'}]});
line.append(tip);
tip.querySelector('.q').focus();
const bubble=tip.querySelector('.bubble');
check(box(bubble).height>0,'the help did not open');
check(box(bubble).bottom<=box(cols).bottom+1,'the help opens '+Math.round(box(bubble).bottom-box(cols).bottom)+' pixels below the visible settings');
check(getComputedStyle(bubble,'::before').height==='8px','no bridge over the gap between the mark and its help');
"#);
}

/// **D-11: a folder of several formats keeps each count on its own format's
/// line, at the folder's top** (`Design/Render Settings § What it will
/// write`, 2026-11-12). The scout's folder at the list's width at 1180, its
/// path wrapping to several lines and *Multilayer EXR* wrapping at its space:
/// each count's top is its format's, the first at the folder's top and the
/// second straight under the first format, not halfway down the folder.
#[test]
fn d11_a_folders_counts_sit_at_its_top_each_beside_its_format() {
    draw_keeping("D-11", (1180, 800), &["render-settings.js"], r#"
import * as rs from './render-settings.js';
host.style.display='none';
const writes=document.createElement('div');writes.className='writes';writes.style.width='265px';document.body.prepend(writes);
rs.aRowIsDrawnInto(writes,{place:'Q_012/EXR/04. Lamps + Shades/Kt + Fx + Gl + Luma + Orb - Hero Product/',the_top:null,counts:[{how_many:'240',format:'Multilayer EXR'},{how_many:'240',format:'PNG'}],group:null},false);
const place=writes.querySelector('.p'), n=[...writes.querySelectorAll('.n')], f=[...writes.querySelectorAll('.f')];
check(box(place).height>box(n[0]).height*3,'the folder did not wrap, so nothing was proved: '+box(place).height);
check(box(f[0]).height>box(n[0]).height*1.5,'Multilayer EXR did not wrap, so nothing was proved');
n.forEach((one,at)=>check(Math.abs(box(one).top-box(f[at]).top)<2,'count '+at+' is not on its format\'s line: '+box(one).top+' against '+box(f[at]).top));
check(Math.abs(box(n[0]).top-box(place).top)<2,'the first count is not at the folder\'s top');
check(box(n[1]).top-box(f[0]).bottom<10,'the second count sits '+Math.round(box(n[1]).top-box(f[0]).bottom)+' pixels under the first format, beside another part of the folder');
"#);
}

/// Telegram's section, drawn by `web/telegram.js` at the given width.
const TELEGRAM: &str = r#"
import * as tgm from './telegram.js';
const theTelegram=async(width,said)=>{host.style.display='none';const sec=document.createElement('section');sec.className='stgs';sec.style.width=width+'px';document.body.prepend(sec);
 tgm.theTelegramSectionIsBuilt(sec,document.body);tell('telegram:the-section',{heading:'Telegram',...said});return sec;};
const on={switchedOn:'yes',theSwitch:'Report to Telegram',bot:'Bot',theBotsUsername:'@a_very_long_render_farm_name_bot',useAnotherBot:'Change bot or token…',token:'Token',theTokenIsHeld:'••••••••••••••••••••',whatAJobReports:'What a job reports',
 choiceIs0:'everything',choiceName0:'Everything',choiceWhat0:'progress, frames, a short video and a contact sheet',choiceIs1:'pictures',choiceName1:'Pictures only',choiceWhat1:'the same, without server status or sound at job start',
 choiceIs2:'minutes',choiceName2:'A picture every',choiceWhat2:'the same as Everything, with fewer pictures and no sound at job start',choiceIs3:'alerts',choiceName3:'Alerts only',choiceWhat3:'endings and questions',choiceIs4:'off',choiceName4:'Off',choiceWhat4:'no automatic job messages',
 theMinutesChoiceIs:'minutes',minutes:'minutes',theDefaultMinutes:'10',theDefaultIs:'everything'};
"#;

#[test]
fn e03_telegrams_button_and_server_names_keep_together() {
    draw("E-03", (690, 1000), &format!("{TELEGRAM}{}", r#"
const names=['4x4090','2x5090','render-node-with-an-extremely-long-name-for-the-studio-farm-number-0042','Сервер для финального рендера','東京レンダーファーム','a','b-node','c-node-03','d-node-04','e-node-05','f-node-06','g-node-07'];
const said={...on,notReachedCount:String(names.length),notReachedLead:'servers without this change yet:',notReachedTail:'Sent when you next connect to them.'};
names.forEach((name,at)=>said['notReached'+at]=name);
const sec=await theTelegram(454,said);
const button=[...sec.querySelectorAll('button')].find(b=>b.textContent==='Change bot or token…');
const note=sec.querySelector('.sunote');
const linesOf=(range)=>new Set([...range.getClientRects()].filter(r=>r.width>0).map(r=>Math.round(r.top))).size;
for (let width=380; width<=470; width+=6) {
  sec.style.width=width+'px';
  const r=document.createRange();r.selectNodeContents(button);check(linesOf(r)===1,'Change bot or token… wraps at '+width);
  const text=note.textContent;
  for (const name of names.filter(n=>n.length<30)) {
    const walk=document.createTreeWalker(note,NodeFilter.SHOW_TEXT);let n, found=null;const start=text.indexOf(name);
    let seen=0;const range=document.createRange();let set=0;
    while((n=walk.nextNode())){const len=n.textContent.length;if(!set&&start<seen+len){range.setStart(n,start-seen);set=1;}if(set&&start+name.length<=seen+len){range.setEnd(n,start+name.length-seen);break;}seen+=len;}
    check(linesOf(range)===1,name+' breaks across two lines at '+width);
  }
}
"#));
}

#[test]
fn e04_telegrams_choices_and_boxes_line_up() {
    draw("E-04", (1280, 800), &format!("{TELEGRAM}{}", r#"
const sec=await theTelegram(700,on);
const lefts=[...sec.querySelectorAll('.fmt.choice3 .fmw')].map(w=>Math.round(box(w).left));
check(lefts.length===5 && Math.max(...lefts)-Math.min(...lefts)<=1,'the descriptions start at '+lefts.join(', '));
const boxes=[...sec.querySelectorAll('.sucard .stgrow > .path')].filter(p=>!p.hidden).map(p=>Math.round(box(p).left));
check(boxes.length===2 && boxes[0]===boxes[1],'Bot and Token start at '+boxes.join(' and '));
const selected=sec.querySelector('.fmt[aria-checked="true"]');
const other=sec.querySelector('.fmt[aria-checked="false"]');
check(selected.querySelector('.rb.on')&&getComputedStyle(selected).borderColor===getComputedStyle(other).borderColor,'the reporting selection is marked beyond its radio dot');
tell('telegram:the-walkthrough',{stage:'paste',makeANewBot:'Make a new bot',useAnExistingBot:'Use an existing bot',cancel:'Cancel',checkBot:'Check bot'});
const submit=document.getElementById('stgbotgo'), cancel=submit.previousElementSibling, actions=submit.parentElement;
check(cancel.textContent==='Cancel'&&box(submit).width===0&&Math.abs(box(cancel).right-box(actions).right)<1,'Cancel is not alone at the right edge before picking a bot route');
document.querySelector('#stgbot .botroute .btn').click();
check(submit.textContent==='Check bot'&&box(submit).width>0&&box(cancel).right<box(submit).left&&Math.abs(box(submit).right-box(actions).right)<1,'Cancel and Check bot are not adjacent after picking a bot route');
document.querySelectorAll('#stgbot .botroute .btn')[1].click();
check(box(cancel).right<box(submit).left&&Math.abs(box(submit).right-box(actions).right)<1,'Cancel and Check bot are not adjacent on the existing-bot route');
"#));
}

#[test]
fn mac_notes_3_to_5_settings_copy_in_place_and_restore_on_the_left() {
    draw("Mac-settings-notes-3-to-5", (690, 800), &format!("{TELEGRAM}{}", r#"
import { theWarningsSwitchedOff } from './said-once.js';
const calls=[];
let botCopyWorks=true;
let tokenCopyWorks=true;
window.__TAURI__.core.invoke=(command,args)=>{
  calls.push({command,args}); return Promise.resolve(command==='the_text_is_copied'?botCopyWorks:tokenCopyWorks);
};
const settings={heading:'Telegram',...on,copyBotName:'Copy bot name',botNameCopied:'Bot name copied.',theBotNameWasNotCopied:'Could not copy the bot name.',copyToken:'Copy token',tokenCopied:'Token copied.',theTokenWasNotCopied:'Could not copy the token.',youMakeTheBot:'Keep the token secret.',whoeverHoldsIt:'Anyone with it can control the bot.'};
const sec=await theTelegram(380,settings);
const toggle=sec.querySelector('.sws');
const start=box(toggle);
const botCopy=sec.querySelector('[aria-label="Copy bot name"]');
const tokenCopy=sec.querySelector('[aria-label="Copy token"]');
const status=sec.querySelector('[role="status"]');
for (const control of [botCopy,tokenCopy]) {
  const field=control.closest('.path');
  check(field && box(control).left>box(field).left && box(control).right<box(field).right,'copy icon is outside its field');
}
check(calls.length===0,'drawing settings reads the clipboard or token');
check(status.closest('.tg-heading') && status.textContent==='','copy status is not in the Telegram heading');
const positions=()=>[...sec.querySelectorAll('h2, .cmp, .sucard, .stgrow, .sucard > p, .fmts')].map(element=>box(element).toJSON());
const atRest=JSON.stringify(positions());
const copyAndCheck=async(control,message,failed=false)=>{
  control.click();await Promise.resolve();await Promise.resolve();
  check(status.textContent===message && status.classList.contains('bad')===failed,'wrong copy feedback');
  check(JSON.stringify(positions())===atRest,'copy feedback moves other settings');
  check(status.scrollWidth===status.clientWidth,'copy feedback is clipped');
};
await copyAndCheck(botCopy,'Bot name copied.');
await copyAndCheck(tokenCopy,'Token copied.');
botCopyWorks=false;
await copyAndCheck(botCopy,'Could not copy the bot name.',true);
tokenCopyWorks=false;
await copyAndCheck(tokenCopy,'Could not copy the token.',true);
check(calls[0]?.command==='the_text_is_copied' && calls[0].args.text===on.theBotsUsername,'bot copy uses the wrong value or command');
check(calls[1]?.command==='the_telegram_token_is_copied' && calls[1].args===undefined,'token copy gives the web view a value to send');
check(tokenCopy.previousElementSibling.textContent==='•'.repeat(20),'the stored token is not masked');
tell('telegram:the-section',{...settings,theTokenIsHeld:'',theTokenIsNotStored:'Token not saved on this computer.'});
check(box(tokenCopy).width===0,'copy is offered for an unsaved token');
toggle.focus();
tell('telegram:the-section',{heading:'Telegram',switchedOn:'no',theSwitch:on.theSwitch,beforeItIsOn:'Job progress and finished frames on Telegram.'});
check(status.textContent==='','copy feedback remains when Telegram is off');
const paragraph=sec.querySelector('.cmp + .hintl');
check(box(toggle).left===start.left && box(toggle).top===start.top && document.activeElement===toggle,'turning off moves the switch or removes its focus');
check(box(paragraph).top>=box(toggle).bottom && box(paragraph).height>0,'the off explanation is not below the switch');
let restored=0;
const warnings=theWarningsSwitchedOff({heading:'Switched-off warnings',count:'3',theCountsWord:'switched off',theControl:'Restore all',onRestore:()=>restored++});
document.body.append(warnings);
const restore=warnings.querySelector('button');
check(box(restore).left===box(warnings.querySelector('h2')).left && box(restore).right<box(warnings.querySelector('.lab')).left,'Restore all is not at the left of its row');
check(!warnings.querySelector('.hintl'),'the explanation was not removed');
restore.click();
check(restored===1,'Restore all does not dispatch its action');
check(theWarningsSwitchedOff({count:'0'}).querySelector('button').disabled,'Restore all is enabled for zero warnings');
"#));
}

#[test]
fn e06_settings_draw_no_empty_frame() {
    draw_keeping("E-06", (1280, 800), &["settings.js"], &format!("{TELEGRAM}{}", r#"
import * as settings from './settings.js';
const sec=await theTelegram(700,{theSettingsWouldNotRead:'Could not read your Telegram settings.'});
const shown=(e)=>box(e).height>0&&box(e).width>0;
const empty=(within)=>[...within.querySelectorAll('.cmp, .folders')].filter(f=>shown(f)&&f.innerText.trim()===''&&![...f.querySelectorAll('button, input')].some(shown));
check(empty(sec).length===0,'Telegram leaves an empty frame where the switch was');
sec.remove();
const page=document.createElement('div');page.style.cssText='width:1066px;height:760px;display:flex;flex-direction:column';document.body.prepend(page);
screen('settings').itIsDrawn(page);
settings.theSettingsSectionIsOpened(settings.TRANSFERS_SECTION);
tell('settings:the-screen',{downloadFolder:'Download folder',speedLimits:'Speed limits',theSettingsWouldNotRead:'Could not read settings.',eachCapIsATotal:'Each limit is the total across all servers.'});
check(empty(page).length===0,'Transfers leaves an empty frame where the caps were');
tell('settings:the-screen',{noCap:'no limit',eachCapIsATotal:'Each limit is the total across all servers.',emptyMeansNoCap:'Empty means no limit.',notifications:'Notifications',theseArriveOnlyWhileRunning:'These need Smoozy to be running.',telegramWorksWhenItIsNot:'Telegram does not.'});
const transfers=page.querySelector('#s-tr');
check(transfers.querySelectorAll('input[placeholder="no limit"]').length===2,'the limit placeholders are missing');
check(transfers.textContent.includes('Each limit is the total across all servers.')&&!transfers.textContent.includes('Empty means no limit.'),'the Transfer limits hint is wrong');
settings.theSettingsSectionIsOpened(settings.WARNINGS_SECTION);
const notifications=page.querySelector('#s-no');
check(notifications.textContent.includes('Notifications')&&!notifications.textContent.includes('These need Smoozy to be running.')&&!notifications.textContent.includes('Telegram does not.'),'the Notifications hint is still drawn');
settings.theSettingsSectionIsOpened(settings.SEARCH_FOLDERS_SECTION);
tell('settings:the-search-folders',{heading:'Search folders',addAFolder:'Add a folder…',noSearchFoldersYet:'No search folders yet.',folderCount:'0'});
check(empty(page).length===0,'an empty folder list is drawn as a line');
check(page.textContent.includes('No search folders yet.'),'an empty folder list says nothing');
"#));
}

/// **The Settings words the two want-12 drawings tell the page**, as
/// `src/surface/settings.rs` sends them.
const APPEARANCE_SAID: &str = "const said=(choice)=>({title:'Settings',transfersSection:'Transfers',searchFoldersSection:'Search folders',warningsSection:'Warnings and notifications',telegramSection:'Telegram',appearanceSection:'Appearance',theme:'Theme',system:'System',light:'Light',dark:'Dark',appearanceIs:choice});";

/// **Want 12 of the product review, 2026-11-29: *System*, *Light* and *Dark*
/// each draw the page in their own colours**, under a light system and under
/// a dark one (`--force-dark-mode`). *Light* and *Dark* hold whatever the
/// system says, with the matching `color-scheme`; *System* removes the
/// attribute and follows the system, as before the choice existed; an answer
/// naming none of the three changes nothing; the row the answer names is the
/// one marked. Before the want nothing set the attribute, so *Dark* under a
/// light system drew light.
///
/// **Each run sets the system's colour scheme it means to test, and never
/// reads the Mac's** (W3's small fix, 2026-11-29): the light run used no flag,
/// so it drew under whatever the Mac was in, and failed every evening when the
/// Mac turned dark by itself. Blink's own `preferredColorScheme` setting is
/// given in both runs — 1 light, 0 dark — and the dark run keeps
/// `--force-dark-mode` beside it, as before.
#[test]
fn want_12_each_appearance_draws_its_own_colours() {
    const SYSTEMS: &[(&str, &str, &[&str])] = &[
        ("light system", "system-light", &["--blink-settings=preferredColorScheme=1"]),
        ("dark system", "system-dark", &["--force-dark-mode", "--blink-settings=preferredColorScheme=0"]),
    ];
    draw_in("Want-12-colours", (1000, 700), &["settings.js"], &format!("{APPEARANCE_SAID}{}", r#"
import * as settings from './settings.js';
host.style.display='none';
const page=document.createElement('div');page.style.cssText='width:900px;height:640px;display:flex;flex-direction:column';document.body.prepend(page);
screen('settings').itIsDrawn(page);
settings.theSettingsSectionIsOpened(settings.APPEARANCE_SECTION);
const systemIsDark=location.hash==='#system-dark';
check(matchMedia('(prefers-color-scheme: dark)').matches===systemIsDark,'the system is not '+(systemIsDark?'dark':'light')+' in this run');
const LIGHT='rgb(253, 253, 252)', DARK='rgb(28, 29, 28)';
const ground=()=>getComputedStyle(document.body).backgroundColor;
const scheme=()=>getComputedStyle(document.documentElement).colorScheme;
const marked=()=>[...page.querySelectorAll('#s-ap .fmt')].filter(r=>r.classList.contains('on')).map(r=>r.textContent);
tell('settings:the-screen',said('light'));
check(document.documentElement.dataset.theme==='light'&&ground()===LIGHT&&scheme()==='light','Light draws '+ground()+' with '+scheme());
check(marked().join()==='Light','Light marks '+marked().join());
tell('settings:the-screen',said('dark'));
check(document.documentElement.dataset.theme==='dark'&&ground()===DARK&&scheme()==='dark','Dark draws '+ground()+' with '+scheme());
check(marked().join()==='Dark','Dark marks '+marked().join());
tell('settings:the-screen',said(undefined));
check(document.documentElement.dataset.theme==='dark','an answer naming no choice changed the theme');
tell('settings:the-screen',said('system'));
check(!('theme' in document.documentElement.dataset),'System left the attribute at '+document.documentElement.dataset.theme);
check(ground()===(systemIsDark?DARK:LIGHT),'System draws '+ground()+' under a '+(systemIsDark?'dark':'light')+' system');
check(marked().join()==='System','System marks '+marked().join());
"#), SYSTEMS);
}

/// **Want 12 of the product review, 2026-11-29: Settings shows the
/// Appearance section at every size.** At the window's usual, smallest
/// ordinary and small-screen widths, in both themes, each picked as the
/// user would pick it: *Appearance* is the fifth
/// item in the section list and fits in it; the section shows its heading and
/// three rows, each name whole, each row inside the section and the window,
/// none on top of another; the other four sections are hidden.
#[test]
fn want_12_settings_shows_appearance_at_every_size() {
    for (window, name) in [((1280, 800), "Want-12-1280"), ((900, 600), "Want-12-900"), ((681, 560), "Want-12-681")] {
        draw_keeping(name, window, &["settings.js"], &format!("{APPEARANCE_SAID}{}", r#"
import * as settings from './settings.js';
host.style.display='none';
const page=document.createElement('div');page.style.cssText='position:fixed;inset:0;display:flex;flex-direction:column';document.body.prepend(page);
screen('settings').itIsDrawn(page);
settings.theSettingsSectionIsOpened(settings.APPEARANCE_SECTION);
// **Each run picks its own theme**, so the dark run draws dark.
tell('settings:the-screen',said(location.hash.slice(1)));
check(document.documentElement.dataset.theme===location.hash.slice(1),'the run is not drawn in '+location.hash.slice(1));
const nav=page.querySelector('.stgnav');
const items=[...nav.querySelectorAll('button')];
check(items.map(b=>b.textContent).join('|')==='Transfers|Search folders|Warnings and notifications|Telegram|Appearance','the section list reads '+items.map(b=>b.textContent).join('|'));
const item=items[4];
check(box(item).width>0&&box(item).right<=box(nav).right+1&&item.scrollWidth<=item.clientWidth+1,'Appearance does not fit the section list: '+JSON.stringify(box(item)));
check(item.getAttribute('aria-current')==='true','Appearance is not the section shown');
const sec=page.querySelector('#s-ap');
check(!sec.hidden&&box(sec).height>0,'the Appearance section is not shown');
check([...page.querySelectorAll('.stgs')].filter(one=>one!==sec).every(one=>one.hidden),'another section shows beside Appearance');
check(sec.querySelector('h2').textContent==='Theme'&&box(sec.querySelector('h2')).height>0,'the heading is not drawn');
const rows=[...sec.querySelectorAll('.fmt')];
check(rows.map(r=>r.textContent).join()==='System,Light,Dark','the rows read '+rows.map(r=>r.textContent).join());
const chosen=rows.find(r=>r.getAttribute('aria-checked')==='true');
const other=rows.find(r=>r.getAttribute('aria-checked')==='false');
check(chosen.querySelector('.rb').classList.contains('on'),'the selected theme has no dot');
for (const part of ['backgroundColor','borderColor','fontWeight']) {
  check(getComputedStyle(chosen)[part]===getComputedStyle(other)[part],'the radio row changes '+part+' when selected');
}
chosen.focus();
check(getComputedStyle(chosen.querySelector('.rb')).boxShadow!=='none','the radio dot has no keyboard focus ring');
for (const r of rows) {
  const n=r.querySelector('.fmn');
  check(box(r).height>0&&box(r).right<=box(sec).right+1&&box(r).right<=innerWidth,'the '+r.textContent+' row leaves the section: '+JSON.stringify(box(r))+' in '+JSON.stringify(box(sec)));
  check(n.scrollWidth<=n.clientWidth+1,'the '+r.textContent+' name is cut');
}
for (let at=1; at<rows.length; at+=1) check(box(rows[at]).top>=box(rows[at-1]).bottom-0.5,'row '+at+' sits on the row above');
check(box(rows[2]).bottom<=innerHeight,'the last row is below the window');
"#));
    }
}

/// **Want 5 of the product review, 2026-11-30: Settings → Transfers shows the
/// *Sleep* / *Keep computer awake* switch at every size**, off by default,
/// invoking `keep_awake_is_switched` on click, fitting cleanly inside `#s-tr`
/// at 1280×800, 900×600 and 681×560 in light and dark themes, and hiding its
/// `.cmp` frame when settings could not be read (E-06).
#[test]
fn want_5_settings_shows_keep_awake_at_every_size() {
    for (window, name) in [
        ((1280, 800), "Want-5-1280"),
        ((900, 600), "Want-5-900"),
        ((681, 560), "Want-5-681"),
    ] {
        draw_keeping(name, window, &["settings.js"], r#"
import * as settings from './settings.js';
host.style.display='none';
const page=document.createElement('div');page.style.cssText='position:fixed;inset:0;display:flex;flex-direction:column';document.body.prepend(page);
const calls=[];
window.__TAURI__.core.invoke=(cmd,args)=>{calls.push([cmd,args]);return Promise.resolve(null);};
screen('settings').itIsDrawn(page);
settings.theSettingsSectionIsOpened(settings.TRANSFERS_SECTION);
const base=(on)=>({
  title:'Settings',transfersSection:'Transfers',searchFoldersSection:'Search folders',
  warningsSection:'Warnings and notifications',telegramSection:'Telegram',appearanceSection:'Appearance',
  downloadFolder:'Download folder',choose:'Choose…',theDownloadFolder:'/Users/artist/Downloads',
  oneDownloadElsewhere:'Each download can use a different folder.',
  speedLimits:'Speed limits',uploading:'Uploading',downloading:'Downloading',noCap:'no limit',perSecond:'MB/s',
  uploadCap:'Upload limit',downloadCap:'Download limit',
  eachCapIsATotal:'Each limit is the total across all servers.',
  sleep:'Sleep',keepComputerAwake:'Keep computer awake',
  preventsIdleSleep:'Prevents idle sleep while transfers or setups\u00a0run.',
  keepAwakeIsOn:on?'yes':'no',
  appearanceIs:location.hash.slice(1)
});
tell('settings:the-screen',base(false));
const sec=page.querySelector('#s-tr');
const headings=[...sec.querySelectorAll('h2')];
check(headings.map(h=>h.textContent).join('|')==='Download folder|Speed limits|Sleep','headings read '+headings.map(h=>h.textContent).join('|'));
const sw=sec.querySelector('button.sws');
check(sw&&!sw.hidden,'Keep computer awake switch is not shown');
check(sw.getAttribute('aria-pressed')==='false'&&!sw.classList.contains('on'),'Keep computer awake is not off by default');
check(sw.getAttribute('aria-label')==='Keep computer awake','aria-label is '+sw.getAttribute('aria-label'));
const row=sw.closest('.trow');
const label=row.querySelector('.tt');
check(label.textContent==='Keep computer awake','label reads '+label.textContent);
check(box(row).height>0&&box(row).right<=box(sec).right+1&&label.scrollWidth<=label.clientWidth+1,'Keep computer awake row overflows '+JSON.stringify(box(row))+' in '+JSON.stringify(box(sec)));
const hints=[...sec.querySelectorAll('p.hintl')];
const sleepHint=hints[hints.length-1];
check(sleepHint.textContent.includes('Prevents idle sleep while transfers or setups')&&box(sleepHint).height>0&&box(sleepHint).right<=box(sec).right+1,'sleep hint missing or overflows');
sw.click();
const switched=calls.find(([c])=>c==='keep_awake_is_switched');
check(switched&&switched[1]&&switched[1].on===true,'clicking switch did not invoke keep_awake_is_switched(true): '+JSON.stringify(calls));
tell('settings:the-screen',base(true));
check(sw.getAttribute('aria-pressed')==='true'&&sw.classList.contains('on'),'Keep computer awake did not turn on');
// Unreadable settings hide the frame (E-06).
tell('settings:the-screen',{...base(false),keepAwakeIsOn:undefined,theSettingsWouldNotRead:'Could not read settings.'});
const shown=(e)=>box(e).height>0&&box(e).width>0;
const empty=[...sec.querySelectorAll('.cmp')].filter(f=>shown(f)&&f.innerText.trim()===''&&![...f.querySelectorAll('button, input')].some(shown));
check(empty.length===0,'unreadable Transfers left an empty .cmp frame');
"#);
    }
}

/// **Note 8 on the Mac test copy, 2026-11-27: search folders reorder by drag
/// alone.** No move buttons and no arrows in the line under the list. The
/// dragged row follows the pointer as a ghost and the rows it passes slide out
/// of its way, by its own height when the rows differ in height; under reduced
/// motion they move without sliding. One save for a drop that changes the
/// order, none for a drop back in place, Esc, a cancelled or lost pointer, or
/// a redraw mid-drag. The arrow keys on a focused grip move its row one place
/// and the focus stays on that grip after the redraw.
#[test]
fn mac_note_8_search_folders_reorder_by_drag_alone() {
    const MOVING_AND_STILL: &[(&str, &str, &[&str])] = &[
        ("light", "light", &[]), ("dark", "dark", &[]),
        ("light, reduced motion", "light", &["--force-prefers-reduced-motion"]),
    ];
    draw_in("Mac-8", (1000, 800), &["settings.js"], r#"
import * as settings from './settings.js';
host.style.display='none';
const still=matchMedia('(prefers-reduced-motion: reduce)').matches;
const asked=[];window.__TAURI__.core.invoke=(c,a)=>{asked.push([c,JSON.stringify(a)]);return Promise.resolve(null);};
Element.prototype.setPointerCapture=function(id){this.__held=id;};
Element.prototype.hasPointerCapture=function(id){return this.__held===id;};
Element.prototype.releasePointerCapture=function(id){if(this.__held===id){this.__held=undefined;this.dispatchEvent(new PointerEvent('lostpointercapture',{pointerId:id}));}};
const page=document.createElement('div');page.style.cssText='width:720px;height:780px;display:flex;flex-direction:column';document.body.prepend(page);
screen('settings').itIsDrawn(page);
settings.theSettingsSectionIsOpened(settings.SEARCH_FOLDERS_SECTION);
const folders=['/Users/a/Work','/Volumes/Archive/'+'a-very-long-folder-name-'.repeat(7),'/Users/a/Libraries/HDRI','/Users/a/Libraries/Textures'];
const said={heading:'Search folders',addAFolder:'Add a folder…',dragToReorder:'Drag to reorder.',theFirstFolderHoldingAMatch:'The first folder with a match is used.',whereOneFolderHoldsTwo:'If one folder has two matches, the check picks one and says which.',reorder:'Reorder',reorderKeys:'ArrowUp ArrowDown',remove:'Remove',folderCount:String(folders.length)};
folders.forEach((f,i)=>said['folder'+i]=f);
const draw=()=>tell('settings:the-search-folders',said);
const list=()=>page.querySelector('.folders');
const rows=()=>[...list().querySelectorAll('.sfrow')];
const grip=(at)=>rows()[at].querySelector('.grip');
const moves=()=>asked.filter(a=>a[0]==='a_search_folder_is_moved').map(a=>a[1]);
const shift=(row)=>new DOMMatrix(getComputedStyle(row).transform).m42;
// Where a row is going: its drawn place under reduced motion, where nothing
// slides; while it slides, the place it slides to (headless Chrome does not
// run a transition's clock).
const bound=(row)=>still?shift(row):parseFloat(getComputedStyle(row).getPropertyValue('--sf-shift')||'0');
const slides=(row)=>row.getAnimations().some(a=>a.transitionProperty==='transform');
const settle=()=>new Promise(go=>setTimeout(go,400));
const fire=(at,kind,y,more)=>grip(at).dispatchEvent(new PointerEvent(kind,{pointerId:1,button:0,buttons:1,clientY:y,clientX:box(grip(at)).left+2,bubbles:true,cancelable:true,...more}));
const middle=(e)=>{const b=box(e);return b.top+b.height/2;};
draw();
check(rows().length===4,'the four folders were not drawn');
// No move buttons, and the line says dragging without arrows.
check(rows().every(r=>[...r.querySelectorAll('button')].map(b=>b.textContent).join()==='Remove'),'a row still carries a button other than Remove: '+rows().map(r=>[...r.querySelectorAll('button')].map(b=>b.textContent||b.getAttribute('aria-label')).join('/')).join(', '));
const how=[...page.querySelectorAll('.hintl')].map(p=>p.textContent).find(t=>t.includes('reorder'))||'';
check(how.startsWith('Drag to reorder.')&&!/arrow/i.test(how),'the line under the list reads: '+how);
check(grip(0).tabIndex===0&&grip(0).getAttribute('aria-label')==='Reorder'&&grip(0).getAttribute('role')==='button'&&grip(0).getAttribute('aria-keyshortcuts')==='ArrowUp ArrowDown','the grip is not a named Tab stop with its keys');
const heights=rows().map(r=>box(r).height);
check(heights[1]>heights[0]+8,'the rows are not of mixed height: '+heights.join(', '));

// A drop that changes the order: row 1 (tall) dragged below row 3.
let tops=rows().map(r=>box(r).top);
let y0=middle(grip(1));
fire(1,'pointerdown',y0);
const ghost=rows()[1];
check(ghost.classList.contains('sfghost')&&getComputedStyle(ghost).opacity<1,'the dragged row is not drawn as a ghost');
const passed=rows()[2];
check(getComputedStyle(passed).transitionDuration===(still?'0s':'0.15s'),'the rows '+(still?'slide under reduced motion':'do not slide')+': '+getComputedStyle(passed).transitionDuration);
const dy=box(list()).bottom-box(rows()[1]).bottom;
fire(1,'pointermove',y0+dy);
check(Math.abs((box(ghost).top-tops[1])-dy)<1,'the ghost is not under the pointer: moved '+(box(ghost).top-tops[1])+' for '+dy);
check(slides(passed)!==still,still?'a passed row slides under reduced motion':'a passed row jumped rather than slid');
await settle();
check(Math.abs(bound(rows()[2])+heights[1])<0.5&&Math.abs(bound(rows()[3])+heights[1])<0.5,'the passed rows did not move up by the ghost\'s height '+heights[1]+': '+bound(rows()[2])+', '+bound(rows()[3]));
check(Math.abs(bound(rows()[0]))<0.5,'a row the ghost did not pass moved');
check(box(ghost).bottom<=box(list()).bottom+0.5,'the ghost left the list');
fire(1,'pointerup',y0+dy);
check(moves().length===1&&moves()[0]==='{"from":1,"to":3}','a changed drop saved '+moves().join(' and '));
await settle();
check(Math.abs(bound(ghost)-(heights[2]+heights[3]))<0.5,'the dropped row did not settle in the gap: '+bound(ghost));
draw();
check(!list().classList.contains('sfdragging')&&rows().every(r=>Math.abs(shift(r))<0.5),'the redraw kept the drag');
asked.length=0;

// A drop back in place saves nothing.
y0=middle(grip(2));fire(2,'pointerdown',y0);fire(2,'pointermove',y0+3);fire(2,'pointerup',y0+3);
check(moves().length===0,'a drop back in place saved');
// Esc during the drag ends it and saves nothing.
y0=middle(grip(0));fire(0,'pointerdown',y0);fire(0,'pointermove',y0+heights[0]+heights[1]/2+6);
grip(0).dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true}));
check(!rows()[0].classList.contains('sfghost')&&rows().every(r=>Math.abs(shift(r))<0.5),'Esc did not put the rows back');
fire(0,'pointerup',y0+heights[0]+heights[1]/2+6);
check(moves().length===0,'a drag ended by Esc saved');
// A cancelled pointer, and a lost one.
for (const end of ['pointercancel','lostpointercapture']) {
 y0=middle(grip(0));fire(0,'pointerdown',y0);fire(0,'pointermove',y0+heights[0]+heights[1]/2+6);
 fire(0,end,y0);fire(0,'pointerup',y0+heights[0]+heights[1]/2+6);
 check(moves().length===0&&!list().classList.contains('sfdragging'),'a drag ended by '+end+' saved or stayed');
}
// A redraw mid-drag.
y0=middle(grip(0));fire(0,'pointerdown',y0);const old=grip(0);fire(0,'pointermove',y0+heights[0]+heights[1]/2+6);
draw();
old.dispatchEvent(new PointerEvent('pointerup',{pointerId:1,button:0,clientY:y0+80,bubbles:true}));
check(moves().length===0&&rows().every(r=>Math.abs(shift(r))<0.5),'a drag cut by a redraw saved or stayed');

// The arrow keys on a focused grip.
const key=(at,k)=>grip(at).dispatchEvent(new KeyboardEvent('keydown',{key:k,bubbles:true,cancelable:true}));
grip(1).focus();key(1,'ArrowUp');
check(moves().length===1&&moves()[0]==='{"from":1,"to":0}','ArrowUp saved '+moves().join(' and '));
draw();
check(document.activeElement===grip(0),'the focus did not follow the row to its new place');
key(0,'ArrowUp');key(3,'ArrowDown');key(2,'Enter');
check(moves().length===1,'a key at the end of the list, or not an arrow, saved: '+JSON.stringify(moves()));
key(2,'ArrowDown');
check(moves().length===2&&moves()[1]==='{"from":2,"to":3}','ArrowDown saved '+JSON.stringify(moves()));
"#, MOVING_AND_STILL);
}

#[test]
fn e11_the_install_box_keeps_install_and_cancel_in_view() {
    draw("E-11", (1600, 560), r#"
import * as su from './set-up.js';
host.style.display='none';
const modal=document.createElement('div');modal.className='modal';document.body.prepend(modal);
const mbox=document.createElement('div');mbox.className='mbox';modal.append(mbox);
const entry=(v)=>({version:v,line:'Released 2026',mark:null,asked:v});
su.theInstallBoxIsDrawn(mbox,{title:'Install Blender',source:'From blender.org',finished:Array.from({length:12},(_,i)=>entry('5.'+i+'.0')),unfinished:[entry('5.4.0-alpha'),entry('5.3.1-rc'),entry('5.3.0-beta')],the_heading:'Experimental builds',or:'Or',choose_a_build:'choose a build',what_smoozy_checks:'Smoozy checks it first.',cancel:'Cancel',install:'Install',versions:'versions'},'made-up');
for (const word of ['Install','Cancel']) {
  const b=[...mbox.querySelectorAll('button')].find(one=>one.textContent===word);
  check(b && box(b).bottom<=box(mbox).bottom && box(b).bottom<=innerHeight,word+' is below the box\'s visible part');
}
"#);
}

/// **The Creator's notes on the test copy, second round, notes 13 and 16: the
/// dependency check's *Stop* is the window's small button, and its turning
/// mark sits on its line's text** — `Design/Dependency Upload & Remap § While
/// it is still reading below a linked file`, as changed 2026-11-13. The real
/// check page draws its header's line while it reads a linked file, and its
/// tools while it searches: each *Stop* is the small button Transfers' *Stop*
/// is (`.mini`), held to the line's height; the mark is the turning mark
/// Render Settings' read line draws, its middle within a pixel and a half of
/// the middle of the words beside it.
#[test]
fn the_checks_stop_is_a_small_button_and_its_mark_sits_on_its_line() {
    draw_keeping("check stop and mark", (1000, 200), &["the-dependency-check.js"], r#"
import * as ck from './the-dependency-check.js';
host.style.display='none';
const panel=document.createElement('div');panel.dataset.panel='chk';panel.style.cssText='padding:16px;width:900px';document.body.prepend(panel);
const head=document.createElement('div');head.className='shead';panel.append(head);
const said={title:words('Dependencies — ',),show_in_files:null,
 the_reading_line:[words('Checked with Blender 5.3.0')],
 still_reading:{pieces:[{said:'Reading'},{value:'shelf_v3.blend'}]},the_line_counts:false,
 the_walks_stop:'Stop'};
ck.theHeadIsDrawn('s1',said,head);
const line=head.querySelector('.sub');
const stop=line&&[...line.querySelectorAll('button')].find(one=>one.textContent==='Stop');
check(stop&&stop.classList.contains('mini'),'the header\'s Stop is not the small button: '+(stop?stop.className:'none'));
const mark=line&&line.querySelector('.spin');
check(mark&&box(mark).width>=8&&box(mark).width<=14,'no turning mark of the read line\'s size on the header\'s line');
const wordsBox=line&&[...line.querySelectorAll('span')].find(one=>one.textContent.startsWith('Reading'));
if(mark&&wordsBox){const r=document.createRange();r.selectNodeContents(wordsBox.firstChild||wordsBox);const text=r.getClientRects()[0]||box(wordsBox);
 const mid=(box(mark).top+box(mark).bottom)/2, textMid=(text.top+text.bottom)/2;
 check(Math.abs(mid-textMid)<=1.5,'the mark sits '+(mid-textMid).toFixed(1)+' pixels off the middle of its words');}
check(line&&box(line).height<=24,'the header\'s line grew to '+(line?box(line).height:0)+' pixels');
const bar=ck.theTools('s1',{the_tools:{how_far:words('Searching your folders — 3 of 4 done'),stop:'Stop',unreadable:[],search_folders:'Search folders…'}},{});
panel.append(bar);
const tstop=[...bar.querySelectorAll('button')].find(one=>one.textContent==='Stop');
check(tstop&&tstop.classList.contains('mini'),'the search\'s Stop is not the small button: '+(tstop?tstop.className:'none'));
"#);
}

/// **Round 4 on the 0.4.0 test copy, note 1: *Stop* stays put** — `Design/
/// Dependency Upload & Remap § While it is still reading below a linked file`,
/// 2026-11-22. The Creator: *"the stop button is always a moving target"*, as
/// the header's line names one linked file after another. *Stop* sits at the
/// line's right end whatever the line says; a long name is cut with an ellipsis
/// on one line, its whole text on hover.
#[test]
fn round_4_note_1_the_checks_stop_does_not_move_as_the_line_changes() {
    draw_keeping("round 4 stop stays", (1000, 260), &["the-dependency-check.js"], r#"
import * as ck from './the-dependency-check.js';
host.style.display='none';
const panel=document.createElement('div');panel.dataset.panel='chk';panel.style.cssText='padding:16px;width:600px';document.body.prepend(panel);
const drawn=(reading,name)=>{const shead=document.createElement('div');shead.className='shead';panel.append(shead);
 const head=document.createElement('div');head.className='htitle';shead.append(head);const grow=document.createElement('span');grow.className='grow';shead.append(grow);
 ck.theHeadIsDrawn('s1',{title:words('Dependencies — '),show_in_files:null,the_reading_line:[words(reading)],
  still_reading:{pieces:[{said:'Reading'},{value:name},{said:'· 4 of 11 linked files checked'}]},the_line_counts:false,the_walks_stop:'Stop'},head);
 const line=head.querySelector('.sub');const stop=[...line.querySelectorAll('button')].find(one=>one.textContent==='Stop');
 const still=line.querySelector('.ckstill');return {line,stop,still};};
const short=drawn('Checked with Blender 5.3.0','a.blend');
const long=drawn('Checked with Blender 5.3.0 · 12 linked files','environment_set_dressing_kitchen_props_shelf_variant_long_name_v0034_final_final.blend');
check(short.stop&&long.stop,'no Stop drawn');
if(short.stop&&long.stop){
 check(Math.abs(box(short.stop).left-box(long.stop).left)<0.5,'Stop moved '+Math.round(box(long.stop).left-box(short.stop).left)+' pixels as the line changed');
 check(Math.abs(box(long.stop).right-box(long.line).right)<1.5,'Stop is not at the line\'s right end');
 check(box(long.line).height<=24,'a long name made the line '+box(long.line).height+' pixels high');
 check(long.still.scrollWidth>long.still.clientWidth&&getComputedStyle(long.still).textOverflow==='ellipsis','a long name is not cut with an ellipsis');
 check((long.still.title||'').includes('variant_long_name_v0034_final_final.blend'),'the whole line is not on hover: '+long.still.title);
 check(box(long.still).right<=box(long.stop).left,'the words run under Stop');}
"#);
}

/// **Render Settings' read-line *Stop* is the same small button as the
/// dependency check's** — `Design/Render Settings § A read can take longer`,
/// as changed 2026-11-13 (the runner's ruling in `The test copy's notes,
/// second round — what landed.md`). The real page draws its header while a
/// read runs: *Stop* is `.mini.inl`, held to the line's height; while the stop
/// is under way it reads *Stopping…*, the same button, unavailable.
#[test]
fn the_read_lines_stop_is_the_checks_small_button() {
    draw_keeping("read stop", (1000, 200), &["render-settings.js"], r#"
import * as rs from './render-settings.js';
host.style.display='none';
const panel=document.createElement('div');panel.dataset.panel='res';panel.style.cssText='padding:16px;width:900px';document.body.prepend(panel);
const said=(stopping)=>({title:{lead:'Render settings —',values:[]},blender:'Blender',the_version_control_is_drawn:false,
 no_blender:[],read_at:[],a_reading_stands:false,read_the_file:'Read the file',read_again:'Read again',reset_all:'Reset all',
 the_read_is_offered:true,the_read_is_underway:true,reading_the_file:'Reading the file',reading_the_walk:'Reading frame 120 of 250',
 the_read_elapsed_seconds:42,stop_read:'Stop',stopping_read:'Stopping…',the_read_is_stopping:stopping,
 the_mismatch:null,the_pick_line:null,the_version_line_held:[],the_search_marks:[]});
for (const stopping of [false,true]) {
  const head=document.createElement('div');head.className='shead';panel.append(head);
  rs.theHeaderIsDrawn('s1',said(stopping),head);
  const line=head.querySelector('.rdline');
  const stop=line&&line.querySelector('[data-box="stop-read"]');
  const word=stopping?'Stopping…':'Stop';
  check(stop&&stop.textContent===word,'the read line has no '+word);
  check(stop&&stop.classList.contains('mini')&&stop.classList.contains('inl'),'the read line\'s '+word+' is not the check\'s small button: '+(stop?stop.className:'none'));
  check(stop&&stop.disabled===stopping,'the read line\'s '+word+' is '+(stop&&stop.disabled?'':'not ')+'unavailable');
  check(line&&box(line).height<=24,'the read line grew to '+(line?box(line).height:0)+' pixels');
}
"#);
}

// ── UI consistency, 2026-11-13 ───────────────────────────────────────────
//
// `Audits/Build/UI consistency — the check, 2026-11-13.md`: things that
// jumped, slid or did not line up. Each test names its finding; each failed
// on the page as it stood before the fixes (`SMOOZY_UI_SIZE_WEB` pointed at
// a copy of `web/` from before), as `UI consistency, the fixes — what
// landed.md` records. Names in them are made up.

/// A request as `web/transfers.js` draws one, with the given files and
/// control, for the Transfers findings.
const A_TRANSFER: &str = r#"
const aFileOf=(path,more)=>({path,state:'',staged:'12582912',expected:'3865470566',staged_size:'12 MB',expected_size:'3.6 GB',of:'of',tail:null,note:null,failure:null,stop:'Stop',...more});
const aRequestOf=(id,more)=>({id,terminal:false,tag_class:'up',arrow:'↑',tag:'Upload',name:{pieces:[{value:'kitchen_v14.blend'},{said:'into'},{value:'/root'}]},name_leads:false,name_ends:false,
 count:words('3 / 12'),ending_class:null,collapsed:false,where_it_goes:{pieces:[{said:'To'},{value:'vast 5080'}]},badge:null,control:{label:'Stop',act:'stop'},also:null,
 started_label:'Started',started_at_millis:'1762988440000',bar:{max:100,value:40},lines:[],files:[aFileOf('frame_0001.exr')],server:'s1',...more});
"#;

#[test]
fn ui01_a_servers_name_starts_where_a_places_name_does() {
    draw("UI-01", (1180, 600), r#"
host.style.display='none';
const rail=(marks)=>{const shell=app(marks);const r=document.createElement('nav');r.className='rail';r.style.width='214px';shell.append(r);
 const sec=document.createElement('div');sec.className='rsec';r.append(sec);
 const place=document.createElement('button');place.className='item';place.innerHTML='<svg class="ric" viewBox="0 0 16 16"><rect width="16" height="16"></rect></svg><span class="lbl">Queue</span>';
 const server=document.createElement('button');server.className='item';server.innerHTML='<span class="badge b1"></span><span class="lbl">Night box</span><span class="rstatus"></span>';
 sec.append(place,server);return {place,server};};
const wide=rail('');
const at=(one)=>box(one.querySelector('.lbl')).left;
check(Math.abs(at(wide.place)-at(wide.server))<0.5,'a server name starts at '+at(wide.server)+', a place name at '+at(wide.place));
const narrow=rail('s1 s2 s3 s4');
check(Math.abs(box(narrow.place).height-box(narrow.server).height)<0.5,'at the narrowest a server row is '+box(narrow.server).height+' and a place row '+box(narrow.place).height);
"#);
}

#[test]
fn ui02_every_screens_title_sits_at_one_place() {
    draw("UI-02", (1180, 400), r#"
host.style.display='none';
const pane=(cls,inner)=>{const p=document.createElement('div');p.style.cssText='width:800px;display:flex;flex-direction:column';document.body.prepend(p);const h=document.createElement('div');h.className=cls;h.innerHTML=inner;p.append(h);return h;};
// All servers' title is its Servers section's heading from 2026-12-06.
const servers=pane('as-head','<h2><button type="button" class="as-fold"><span class="chev">▼</span><span class="as-name">Servers</span></button></h2><button type="button" class="as-plus"></button>');
const queue=pane('qhead','<h1>Queue</h1>');
const top=(h)=>box(h.querySelector('.as-name, h1')).top-box(h).top;
check(Math.abs(top(servers)-top(queue))<0.5,'the title sits '+top(servers)+' down on All servers and '+top(queue)+' on Queue');
check(Math.abs(box(servers).height-box(queue).height)<0.5,'the header is '+box(servers).height+' high on All servers and '+box(queue).height+' on Queue');
"#);
}

#[test]
fn ui03_a_rendering_rows_name_keeps_its_width_as_its_state_flips() {
    draw("UI-03", (1180, 600), r#"
import './the-queue.js';
host.style.display='none';
const view=document.createElement('div');view.style.cssText='width:1100px;height:560px;display:flex;flex-direction:column';document.body.prepend(view);
screen('queue').itIsDrawn(view);
const said=(state,held)=>({theHeading:'Queue',lineCount:'1',line0Server:'s1',line0Name:'4000ada',rowCount:'1',row0Job:'j1',row0Line:'0',
 row0Name:'a_long_job_name_that_is_cut_short_somewhere_in_its_row_v14',row0State:state,row0StateIs:'run',row0StateHeld:held,row0Renderlet:'40',row0Whole:'20'});
// The two words differ by a few pixels in the Mac's face and by less in
// Chrome's, so the test makes the other word plainly longer: what is held is
// whatever the application sends.
tell('queue:the-queue',said('Rendering','Finishing the frame'));
const name=()=>view.querySelector('.qrow .qn');
check(name(),'no row was drawn');
const a=name()&&box(name()).width;
tell('queue:the-queue',said('Finishing the frame','Rendering'));
const b=name()&&box(name()).width;
check(Math.abs(a-b)<0.5,'the name is '+a+' wide beside one word and '+b+' beside the word it flips to');
"#);
}

#[test]
fn ui04_blenders_estimate_aligns_left_on_its_own_line_and_keeps_its_room() {
    // Wide enough that the figures and the estimate share a line in any face.
    draw("UI-04", (1500, 700), r#"
import './the-queue.js';
import { thePagesAreMarked } from './panes.js';
host.style.display='none';
const view=document.createElement('div');view.style.cssText='width:1460px;height:660px;display:flex;flex-direction:column';document.body.prepend(view);
screen('queue').itIsDrawn(view);
const parts=(estimate)=>{const p={progNow0Lead:'Frame',progNow0Value:'148/240',progNow1Value:'12/16',progNow1Trail:'samples in this tile'};
 if(estimate){p.progNow2Value='~1m 40s';p.progNow2Trail='left';p.progNow3Lead='·';p.progNow4Lead='Blender’s estimate';p.progNowEstimateFrom='2';p.progNowCount='5';}else p.progNowCount='2';return p;};
const said=(estimate,samples)=>({theHeading:'Queue',lineCount:'1',line0Server:'s1',line0Name:'4000ada',rowCount:'1',row0Job:'j1',row0Line:'0',row0Name:'cloth',row0State:'Rendering',row0StateIs:'run',
 entryJob:'j1',entryName:'cloth',renderingNow:'Rendering now',wholeJob:'Whole job',progNowAt:'40',progWhole:'20',...parts(estimate),progNow1Value:samples});
tell('queue:the-queue',said(true,'12/16'));
const line=()=>view.querySelector('.pline'), bar=()=>view.querySelector('.bar.big');
check(line()&&bar(),'no Rendering now line was drawn');
if(line()&&bar()){
 const est=[...line().children].pop();
 check(box(est).top<box(line().firstElementChild).bottom,'the wide case must fit on one line');
 check(Math.abs(box(est).right-box(line()).right)<1,'the estimate ends '+Math.round(box(line()).right-box(est).right)+' pixels short of the line\'s end');
 const barAt=box(bar()).top, estAt=box(est).left;
 tell('queue:the-queue',said(true,'120/1024'));
 const est2=[...line().children].pop();
 check(Math.abs(box(est2).left-estAt)<1,'the estimate slid '+Math.round(box(est2).left-estAt)+' pixels when the sample count grew');
 view.style.width='800px';
 thePagesAreMarked();
 check(box(est2).top>=box(est2.previousElementSibling).bottom,'the narrow case must wrap the estimate');
 check(Math.abs(box(est2).left-box(line()).left)<1,'a wrapped estimate must start at the left edge');
 const wrappedBarAt=box(bar()).top;
 tell('queue:the-queue',said(false,'120/1024'));
 check(Math.abs(box(bar()).top-wrappedBarAt)<0.5,'the wrapped estimate lost its space');
 view.style.width='1460px';
 thePagesAreMarked();
 check(Math.abs(box(bar()).top-barAt)<0.5,'the bar moved '+Math.round(box(bar()).top-barAt)+' pixels when Blender\'s newest line carried no estimate');
 tell('queue:the-queue',said(true,'120/1024'));
 check(Math.abs(box(line().querySelector('.pest')).right-box(line()).right)<1,'the estimate did not return to the right');
}
"#);
}

#[test]
fn queue_progress_wraps_long_layers_and_holds_room_for_sample_counts() {
    for (width, height) in [(781, 560), (1366, 720)] {
        draw("queue-progress", (width, height), r#"
import './the-queue.js';
host.style.display='none';
const shell=app(innerWidth===781 ? 's1 s2 s3' : '');
shell.style.cssText='height:100%;grid-template-rows:minmax(0,1fr)';
shell.innerHTML='<div class="body"><nav class="rail"></nav><main class="main"></main></div>';
const view=shell.querySelector('main');
screen('queue').itIsDrawn(view);
const job={theHeading:'Queue',lineCount:'1',line0Server:'s1',line0Name:'Studio',rowCount:'1',
 row0Job:'j1',row0Line:'0',row0Name:'cloth',row0State:'Rendering',row0StateIs:'run',
 entryJob:'j1',entryName:'cloth',renderingNow:'Rendering now',wholeJob:'Whole job',
 progNowAt:'25',progWhole:'20',progNow0Lead:'Frame',progNow0Value:'148'};
const layer='Master_Beauty_Environment_Reflections_ShadowCatcher_v03';
tell('queue:the-queue',{...job,progNowCount:'3',progNow1Value:layer,
 progNow2Value:'1024/4096',progNow2Trail:'samples',progNow2Binds:'yes'});
const body=view.querySelector('.qdbody');
const name=[...body.querySelectorAll('.pline .mono')].find(el=>el.textContent===layer);
check(name && [...name.getClientRects()].every(r=>r.right<=box(body).left+body.clientWidth+1),
 'the complete layer name must fit inside the job');
check(body.scrollWidth<=body.clientWidth+1,'the layer adds horizontal scrolling');
const positions=(sample)=>{
 tell('queue:the-queue',{...job,progNowCount:'5',progNow1Value:sample+'/4096',progNow1Trail:'samples',
  progNow1Binds:'yes',progNow2Value:'00:01.40',progNow2Trail:'left',progNow2Binds:'yes',
  progNow3Lead:'·',progNow4Lead:'Blender’s estimate',progNowEstimateFrom:'2'});
 const estimate=view.querySelector('.pline .pest'), line=estimate.parentElement;
 const alone=box(estimate).top>=box(estimate.previousElementSibling).bottom;
 const edge=alone?'left':'right';
 check(Math.abs(box(estimate)[edge]-box(line)[edge])<1,'estimate should align '+edge+' at '+sample+' samples');
 return [...view.querySelectorAll('.qdmain .prog .bar')].map(el=>box(el).top);
};
const start=positions(1);
check(start.length===2,'both progress bars must be visible');
for (const sample of [10,100,1024,4096]) {
 const now=positions(sample);
 check(now.length===2 && now.every((top,i)=>Math.abs(top-start[i])<0.5),
  'at '+sample+' samples the bars moved from '+start+' to '+now);
}
"#);
    }
}

#[test]
fn ui05_a_files_figure_has_even_digits_and_the_requests_wording() {
    draw_keeping("UI-05", (1180, 300), &["transfers.js"], &format!("{A_TRANSFER}{}", r#"
import * as transfers from './transfers.js';
host.style.display='none';
const holder=document.createElement('div');holder.id='tscroll';holder.style.width='1000px';document.body.prepend(holder);
holder.append(transfers.aRequest(aRequestOf('r1')));
const figure=holder.querySelector('.tf .tm .rqs');
check(figure,'the file has no figure in its last column');
check(figure&&figure.textContent.includes('12 MB')&&figure.textContent.includes('3.6 GB'),'the figure reads '+(figure&&figure.textContent)+', not as Files words a size');
check(figure&&getComputedStyle(figure).fontVariantNumeric.includes('tabular-nums'),'the figure\'s digits are not of one width');
import {theCountdown} from './the-underway-shape.js';
const count=theCountdown(Date.now()/1000+12,{in:'retrying in',now:'retrying now',unit:'s'});holder.append(count);
check(getComputedStyle(count).fontVariantNumeric.includes('tabular-nums'),'retrying in 12s has digits of uneven width (finding 51)');
"#));
}

#[test]
fn ui06_a_redraw_keeps_a_files_menu_open_and_moves_no_row() {
    draw_keeping("UI-06", (1180, 600), &["transfers.js"], &format!("{A_TRANSFER}{}", r#"
import * as transfers from './transfers.js';
host.style.display='none';
const view=document.createElement('div');view.style.cssText='width:1000px;height:560px;display:flex;flex-direction:column';document.body.prepend(view);
screen('transfers').itIsDrawn(view);
const said={heading:'Transfers',speeds:null,caps:words('No caps'),settings:'Settings',show:'Show',every_server:'All servers',servers:[],showing:'',
 requests:[aRequestOf('r1',{files:[aFileOf('frame_0001.exr'),aFileOf('frame_0002.exr')]}),aRequestOf('r2')],foot:words('2 requests'),the_rails_figure:''};
transfers.theScreenIsDrawn(said);
const second=()=>view.querySelector('[data-request="r2"]');
const before=box(second()).top;
const row=view.querySelector('.tf');row.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true}));
const menu=()=>view.querySelector('.transfers-ctx');
check(menu(),'no menu opened');
check(Math.abs(box(second()).top-before)<0.5,'opening the menu pushed the next request down '+Math.round(box(second()).top-before)+' pixels');
const stop=menu()&&menu().querySelector('button');if(stop)stop.focus();
transfers.theScreenIsDrawn(said);
check(menu()&&menu().isConnected,'the menu went when the list was drawn again');
check(document.activeElement&&document.activeElement.closest('.transfers-ctx'),'the keyboard\'s place on Stop went when the list was drawn again');
"#));
}

#[test]
fn ui07_a_requests_count_sits_at_the_headers_right_end() {
    draw_keeping("UI-07", (1180, 300), &["transfers.js"], &format!("{A_TRANSFER}{}", r#"
import * as transfers from './transfers.js';
host.style.display='none';
const holder=document.createElement('div');holder.id='tscroll';holder.style.width='1000px';document.body.prepend(holder);
const one=transfers.aRequest(aRequestOf('r1'));
const two=transfers.aRequest(aRequestOf('r2',{tag_class:'auto',tag:'Auto-download',control:{label:'Turn off',act:'turn-off'},also:{label:'Download remaining',act:'download-remaining'}}));
holder.append(one,two);
const count=(r)=>box(r.querySelector('.rqm')).right;
check(Math.abs(count(one)-count(two))<0.5,'the counts end at '+count(one)+' and '+count(two));
"#));
}

#[test]
fn ui20_ui41_ui42_file_bars_and_stripes_are_the_drawings() {
    draw_keeping("UI-20", (1180, 600), &["transfers.js"], &format!("{A_TRANSFER}{}", r#"
import * as transfers from './transfers.js';
host.style.display='none';
const view=document.createElement('div');view.style.cssText='width:1000px;height:560px;display:flex;flex-direction:column';document.body.prepend(view);
screen('transfers').itIsDrawn(view);
const files=[aFileOf('frame_0001.exr'),aFileOf('frame_0002.exr',{state:'waitpart',tail:'uploaded',stop:null}),aFileOf('frame_0003.exr',{state:'waiting',staged:null,expected:null,staged_size:null,expected_size:null,tail:'queued'})];
transfers.theScreenIsDrawn({heading:'Transfers',speeds:null,caps:words('No caps'),settings:'Settings',show:'Show',every_server:'All servers',servers:[],showing:'',
 requests:[aRequestOf('r1',{group_heading:'In progress',files}),aRequestOf('r2'),aRequestOf('r3',{group_heading:'Finished'}),aRequestOf('r4')],foot:words('4 requests'),the_rails_figure:''});
const rows=[...view.querySelector('[data-request="r1"]').querySelectorAll('.tf')];
const bar=(r)=>r.querySelector('.tb');
check(rows.length===3,'the files were not drawn');
if(rows.length===3){
 check(Math.abs(box(bar(rows[0])).height-3)<0.5,'a file\'s bar is '+box(bar(rows[0])).height+' pixels, not the drawing\'s 3 (finding 20)');
 check(getComputedStyle(bar(rows[2])).backgroundColor!=='rgba(0, 0, 0, 0)'&&box(bar(rows[2])).height>0,'a queued file shows no track (finding 20)');
 check(Math.abs(box(bar(rows[1])).width-box(bar(rows[0])).width)<0.5,'a part-sent file\'s bar is '+box(bar(rows[1])).width+' wide beside '+box(bar(rows[0])).width+' (finding 41)');
 const tail=rows[1].querySelector('.tm');
 check(tail&&tail.textContent.includes('12 MB')&&tail.textContent.includes('uploaded'),'a part-sent file\'s figure is not in its last column (finding 41): '+(tail&&tail.textContent));
}
const ground=(id)=>getComputedStyle(view.querySelector('[data-request="'+id+'"]')).backgroundColor;
check(ground('r2')!==ground('r1')&&ground('r4')===ground('r2')&&ground('r3')===ground('r1'),'the stripes count the headings: '+['r1','r2','r3','r4'].map(ground).join(', ')+' (finding 42)');
const fills=getComputedStyle(document.documentElement);
const upload=fills.getPropertyValue('--upload-fill').trim();
const download=fills.getPropertyValue('--download-fill').trim();
check(upload&&download&&upload!==download,'upload and download must have distinct visible fills');
for (const [kind, expected] of [['up',upload],['dep',upload],['dn',download],['auto',download]]) {
 const request=transfers.aRequest(aRequestOf(kind,{tag_class:kind,bar:{value:4,max:10},files:[aFileOf('frame_0001.exr')]}));
 view.append(request);
 const progress=request.querySelectorAll('progress');
 check(progress.length===2,kind+' needs both its whole and per-file bars');
 for(const el of progress) check(getComputedStyle(el).getPropertyValue('--progress-fill').trim()===expected,kind+' drew the wrong transfer direction');
}
"#));
}

/// **Note 7 on the Mac test copy, 2026-11-27: each server light is the colour
/// of its own progress bar** — blue for uploads, green for downloads, in a
/// light and a dark system and under both theme overrides. The lights pulse,
/// and under reduced motion they keep the colour and stop.

#[test]
fn mac_note_7_the_transfer_progress_bars_keep_their_colours() {
    const FOUR_THEMES_AND_STILL: &[(&str, &str, &[&str])] = &[
        ("light", "light", &[]), ("dark", "dark", &[]),
        ("system light", "system", &[]), ("system dark", "system", &["--force-dark-mode"]),
        ("dark, reduced motion", "dark", &["--force-prefers-reduced-motion"]),
    ];
    draw_in("Mac-7", (1180, 600), &["transfers.js"], &format!("{A_TRANSFER}{}", r#"
import * as transfers from './transfers.js';
host.style.display='none';
const still=matchMedia('(prefers-reduced-motion: reduce)').matches;
const paint=(colour)=>{const p=document.createElement('span');p.style.backgroundColor=colour;document.body.append(p);const v=getComputedStyle(p).backgroundColor;p.remove();return v;};
const view=document.createElement('div');view.style.width='1000px';document.body.prepend(view);
const filesBar=(kind)=>{const b=document.createElement('progress');b.className='underway-bar '+kind;b.max=10;b.value=4;view.append(b);return paint(getComputedStyle(b).getPropertyValue('--progress-fill').trim());};
const requestBars=(kind)=>{const r=transfers.aRequest(aRequestOf(kind,{tag_class:kind,bar:{value:4,max:10},files:[aFileOf('frame_0001.exr')]}));view.append(r);
 return [...r.querySelectorAll('progress')].map(b=>paint(getComputedStyle(b).getPropertyValue('--progress-fill').trim()));};
const drawnBar=(kind)=>{const t=document.createElement('div');t.className=kind;t.innerHTML='<span class="tb"><i></i></span>';view.append(t);return getComputedStyle(t.querySelector('i')).backgroundColor;};
const root=getComputedStyle(document.documentElement);
check(document.documentElement.dataset.theme!=='system'||matchMedia('(prefers-color-scheme: dark)').matches===(root.getPropertyValue('--bg').trim()==='#1c1d1c'),'the system theme was not the one asked for');
for (const [kind, files, kinds, drawn] of [['upload','fup',['up','dep'],'transfer-upload'],['download','fdown',['dn','auto'],'transfer-download']]) {
 const colour=paint(root.getPropertyValue(kind==='upload'?'--upload-fill':'--download-fill').trim());
 const bars=[filesBar(files),...kinds.flatMap(requestBars),drawnBar(drawn)];
 check(bars.length>=4&&bars.every(b=>b===colour),'the '+kind+' bars differ: '+bars.join(', '));
 check(colour!=='rgba(0, 0, 0, 0)','the '+kind+' bars have no colour');
}

"#), FOUR_THEMES_AND_STILL);
}

#[test]
fn ui08_ui43_the_servers_window_beside_the_steps_stays_put() {
    draw("UI-08", (1180, 500), r#"
host.style.display='none';
const card=document.createElement('div');card.style.width='860px';document.body.prepend(card);
card.innerHTML='<div class="suwork"><ol class="steps"><li class="done"><span>Check the server</span></li><li class="now"><span>Download Blender 5.2.2</span> <span class="stm tnum">1 of 352 MB</span></li><li><span>Install Blender</span></li></ol><div class="log"><span class="qlines mono"><span>line one</span></span><button type="button">Server output</button></div></div>';
const log=card.querySelector('.log');const at=box(log).left;
const now=card.querySelector('li.now .stm');now.textContent='214 of 352 MB';
check(Math.abs(box(log).left-at)<0.5,'the window slid '+Math.round(box(log).left-at)+' pixels as the figure ticked');
card.querySelector('li.now').className='done';
check(Math.abs(box(log).left-at)<0.5,'the window slid '+Math.round(box(log).left-at)+' pixels when the step ended');
const note=document.createElement('span');note.className='stnote';note.textContent='The server is restarting. Cancel stops waiting, not the restart. And a few more words so it is long.';
card.querySelector('li:last-child').append(note);
check(Math.abs(box(log).left-at)<0.5&&box(log).top<box(card.querySelector('.steps')).bottom,'the restart note pushed the window aside or under the steps (finding 43)');
"#);
}

#[test]
fn ui10_ui11_files_bar_and_version_tag_sit_where_they_belong() {
    draw("UI-10", (1100, 400), r#"
const bar=document.createElement('div');bar.className='fbar';bar.style.width='1000px';document.body.prepend(bar);
bar.innerHTML='<span>Uploads go to <span class="mono">kitchen/</span></span><span class="grow"></span><span>5 files · 61 GB free</span><label class="mcheck"><input type="checkbox">Show hidden files</label>';
const last=bar.lastElementChild;
check(box(bar).right-box(last).right<30,'Show hidden files ends '+Math.round(box(bar).right-box(last).right)+' pixels from the bar\'s right end (finding 10)');
const entry=files.aRow({...row('kitchen_v14.blend'),saved_with:'5.3'});list.append(entry);
const text=entry.querySelector('.fname-text'), tag=entry.querySelector('.ver');
check(text&&tag&&box(tag).left-box(text).right<12,'the version sits '+(text&&tag?Math.round(box(tag).left-box(text).right):'?')+' pixels after the name (finding 11)');
"#);
}

#[test]
fn ui12_the_checks_sizes_and_dots_line_up_down_the_list() {
    draw("UI-12", (1100, 400), r#"
host.style.display='none';
const rows=document.createElement('div');rows.className='rows';rows.style.width='900px';document.body.prepend(rows);
const one=(acts)=>{const r=document.createElement('div');r.className='row';r.innerHTML='<span class="what"><span class="nm mono">bark.png</span></span><span class="sz mono">31 MB</span><span class="acts">'+acts+'</span>';rows.append(r);return r;};
const held='<span class="fx held" aria-hidden="true">×</span>', more='<button type="button" class="more">⋯</button>';
const a=one('<button type="button" class="a">Retry</button>'+more+'<button type="button" class="fx">×</button>');
const b=one('<button type="button" class="a">Locate…</button>'+more+held);
const c=one(more+held);
const right=(r)=>box(r.querySelector('.sz')).right, dots=(r)=>box(r.querySelector('.more')).left;
check(Math.abs(right(a)-right(b))<0.5&&Math.abs(right(a)-right(c))<0.5,'the sizes end at '+[a,b,c].map(right).join(', '));
check(Math.abs(dots(a)-dots(b))<0.5&&Math.abs(dots(a)-dots(c))<0.5,'the ⋯ start at '+[a,b,c].map(dots).join(', '));
check(getComputedStyle(b.querySelector('.fx.held')).visibility==='hidden','the cross\'s room is seen');
"#);
}

#[test]
fn ui13_historys_frame_counts_line_up() {
    draw("UI-13", (1100, 400), r#"
host.style.display='none';
const scroll=document.createElement('div');scroll.style.width='520px';document.body.prepend(scroll);
const one=(ending,when)=>{const r=document.createElement('button');r.className='hrow';r.innerHTML='<span class="hn">cloth</span><span class="hnum mono">60/240</span><span class="qst e-fail">'+ending+'</span><span class="hm">Night box</span><span class="hnum mono dim">2h 14m</span><span class="hwhen">'+when+'</span>';scroll.append(r);return r;};
const rows=[one('Failed','14:03'),one('Unknown if started','Nov 12, 14:03'),one('Interrupted','09:41')];
const ends=rows.map(r=>Math.round(box(r.querySelector('.hnum')).right*2)/2);
check(new Set(ends).size===1,'the frame counts end at '+ends.join(', '));
check(getComputedStyle(rows[0].querySelector('.hwhen')).fontVariantNumeric.includes('tabular-nums'),'the time\'s digits are uneven');
"#);
}

#[test]
fn ui15_ui16_ui48_a_read_moves_nothing_and_its_answer_sits_at_the_left() {
    draw_keeping("UI-15", (1000, 300), &["render-settings.js"], r#"
import * as rs from './render-settings.js';
host.style.display='none';
const panel=document.createElement('div');panel.dataset.panel='set';panel.style.cssText='padding:16px;width:900px';document.body.prepend(panel);
const said=(reading)=>({title:{lead:'Render settings —',values:[]},blender:'Blender',the_version_control_is_drawn:true,
 no_blender:[],read_at:[],a_reading_stands:true,read_the_file:'Read the file',read_again:'Read again',reset_all:'Reset all',
 the_read_is_offered:true,the_read_is_underway:reading,reading_the_file:'Reading the file',reading_the_walk:reading?'Reading frame 120 of 250':null,
 the_read_elapsed_seconds:reading?42:null,stop_read:'Stop',stopping_read:'Stopping…',the_read_is_stopping:false,
 the_mismatch:null,the_pick_line:'Latest on this server.',the_version_line_held:[],the_search_marks:[],the_versions:[{build:'/opt/blender-5.2.1/blender',answered:'5.2.1',picked:true}],latest_on_this_server:'Latest on this server.'});
const head=(reading)=>{const h=document.createElement('div');h.className='shead';panel.append(h);rs.theHeaderIsDrawn('s1',said(reading),h);return h;};
const still=head(false), reading=head(true);
check(Math.abs(box(still).height-box(reading).height)<0.5,'a read makes the header '+box(reading).height+' high against '+box(still).height+', moving the settings below');
const line=[...reading.querySelectorAll('.rdline')].find(one=>!one.classList.contains('pkheld'));
check(line&&getComputedStyle(line).fontVariantNumeric.includes('tabular-nums'),'the read\'s clock and frame have uneven digits (finding 16)');
const answer=still.querySelector('[data-box="read-answer"]');
check(answer&&getComputedStyle(answer).paddingLeft==='0px','Reading stopped. sits '+(answer&&getComputedStyle(answer).paddingLeft)+' in from the header\'s left edge (finding 48)');
"#);
}

#[test]
fn ui17_ui18_a_box_grows_downward_and_its_buttons_are_one_height() {
    draw("UI-17", (1000, 700), r#"
host.style.display='none';
const shell=document.createElement('div');shell.style.cssText='position:relative;width:1000px;height:700px';document.body.prepend(shell);
const modal=document.createElement('div');modal.className='modal';shell.append(modal);
const mbox=document.createElement('div');mbox.className='mbox';modal.append(mbox);
mbox.innerHTML='<h3>Add a server</h3><p class="msub">Paste the line your provider gives you.</p><div class="mrow"><span class="grow"></span><button type="button" class="btn quiet">Cancel</button><button type="button" class="btn holds" data-held="Add and set up">Add</button></div>';
const top=box(mbox).top, cancel=mbox.querySelector('.quiet'), add=mbox.querySelector('.holds');
const more=document.createElement('p');more.className='msub';more.textContent='A second line that grows the box.';mbox.insertBefore(more,mbox.querySelector('.mrow'));
check(Math.abs(box(mbox).top-top)<0.5,'the box\'s top moved '+Math.round(box(mbox).top-top)+' pixels as it grew (finding 17)');
check(Math.abs(box(cancel).height-box(add).height)<0.5,'Cancel is '+box(cancel).height+' high beside '+box(add).height+' (finding 18)');
const at=box(cancel).left;add.textContent='Add and set up';
check(Math.abs(box(cancel).left-at)<0.5,'Cancel slid '+Math.round(box(cancel).left-at)+' pixels when Add read Add and set up (finding 18)');
const row=document.createElement('div');row.className='mact';row.innerHTML='<button type="button" class="btn quiet">Cancel</button>';mbox.append(row);
const alone=box(row.firstElementChild).height;
check(Math.abs(alone-box(add).height)<0.5,'Cancel alone is '+alone+' high, '+box(add).height+' beside a main button (finding 18)');
"#);
}

#[test]
fn ui19_ui61_the_last_switch_draws_no_second_line_and_its_answer_lines_up() {
    draw("UI-19", (900, 400), r#"
host.style.display='none';
const sec=document.createElement('section');sec.className='stgs';sec.style.width='600px';document.body.prepend(sec);
const cmp=document.createElement('div');cmp.className='cmp';sec.append(cmp);
const one=(name,said)=>{const b=document.createElement('div');b.className='trowbox';b.innerHTML='<div class="trow"><button type="button" class="sws"><i></i></button><span class="tt">'+name+'</span></div><div class="stg-answer"></div>';
 if(said){const p=document.createElement('p');p.textContent=said;b.lastElementChild.append(p);}cmp.append(b);return b;};
one('A job finishes');const last=one('A job fails','Could not save. Try again.');
const row=last.querySelector('.trow');
check(getComputedStyle(row).borderBottomWidth==='0px','the last switch keeps its own line above the box\'s border');
const p=last.querySelector('.stg-answer p');
check(Math.abs(box(p).left-box(row.querySelector('.sws')).left)<0.5,'a failed save starts '+Math.round(box(p).left-box(row.querySelector('.sws')).left)+' pixels from the rows (finding 61)');
"#);
}

#[test]
fn ui21_the_connect_control_centres_the_ring_and_words_at_one_width() {
    draw("UI-21", (1180, 400), r#"
import * as servers from './servers.js';
host.style.display='none';
const sec=document.createElement('section');sec.className='as-sec sv-sec';sec.style.width='900px';document.body.prepend(sec);
const r=document.createElement('div');r.className='svrow';
r.innerHTML='<span class="svmain"></span><span class="svwork"></span><span class="svhw"></span><span class="svacts"></span>';
sec.append(r);
const acts=r.querySelector('.svacts');
const head=document.createElement('div');head.className='mtop';head.style.width='800px';head.innerHTML='<h1>Night box</h1><span class="addr mono">root@203.0.113.62</span><span></span>';sec.append(head);
for (const holder of [acts,head.lastElementChild]) {
  const mount=row=>{
    const button=servers.theConnectControl(row);
    holder.replaceChildren(button);
    return button;
  };
  checkConnectionStates(mount,(btn,label)=>{
    const dot=box(btn.querySelector('.cdot')), text=box(btn.querySelector('.cnow')), border=box(btn);
    const middleY=rect=>(rect.top+rect.bottom)/2;
    check(Math.abs(middleY(dot)-middleY(border))<1.5&&Math.abs(middleY(dot)-middleY(text))<1.5,label+' dot is not vertically aligned with text');
    check(border.width===150,label+' button does not keep the list\'s 150 pixels');
  },'s1');
}
"#);
}

#[test]
fn ui23_a_keys_check_mark_takes_no_line() {
    draw("UI-23", (1180, 400), r#"
host.style.display='none';
const list=document.createElement('div');list.className='ky-list';list.style.width='900px';document.body.prepend(list);
const row=(checking)=>{const r=document.createElement('div');r.className='ky-row';r.innerHTML='<div class="ky-main"><span class="ky-name">Studio MacBook Pro</span><span class="ky-fp mono">SHA256:abc</span><span class="ky-where mono">~/.ssh/id_ed25519</span>'+(checking?'<span class="ky-why ky-slot uway" aria-disabled="true"><span class="uwl">Checking</span><i class="spin"></i></span>':'')+'</div><span class="ky-acts"></span>';list.append(r);return r;};
const a=row(true), b=row(false);
check(Math.abs(box(a).height-box(b).height)<0.5,'a row is '+box(a).height+' high while checked and '+box(b).height+' after');
const spin=a.querySelector('.spin');
check(Math.abs(box(spin).left-box(a.querySelector('.ky-where')).left)<12,'the mark sits '+Math.round(box(spin).left-box(a.querySelector('.ky-where')).left)+' pixels right of where the answer appears');
"#);
}

#[test]
fn ui24_ui62_a_cross_and_a_pick_keep_their_room() {
    draw("UI-24", (1180, 400), r#"
host.style.display='none';
const col=document.createElement('div');col.style.width='600px';document.body.prepend(col);
const set=(cross)=>{const s=document.createElement('div');s.className='set';s.innerHTML='<span class="k">Range</span><span class="fld w-list mono">1-240</span>'+(cross?'<button type="button" class="clear">✕</button>':'<span class="clear held" aria-hidden="true">✕</span>')+'<span class="after">240 frames</span>';col.append(s);return s;};
const a=set(true), b=set(false);
check(Math.abs(box(a.querySelector('.after')).left-box(b.querySelector('.after')).left)<0.5,'240 frames moves when a range is typed');
check(getComputedStyle(b.querySelector('.clear')).visibility==='hidden','the held cross is seen');
const pick=(label)=>{const p=document.createElement('span');p.className='pick w-tex';p.innerHTML='<button type="button" class="pkb">'+label+'</button>';col.append(p);return Math.round(box(p).width);};
check(pick('No Limit')===pick('128'),'the Texture Limit dropdown changes width with its pick (finding 62)');
"#);
}

#[test]
fn ui25_ui27_ui28_files_omits_pastes_room_and_keeps_even_times_and_an_editing_rows_cells() {
    draw("UI-25", (1280, 600), r#"
const bar=document.createElement('div');bar.className='ftools';host.prepend(bar);
bar.innerHTML='<button type="button" class="ib"><svg viewBox="0 0 16 16"><rect width="16" height="16"></rect></svg></button><span class="ib held" aria-hidden="true"></span><span class="tdiv"></span><button type="button" class="ib danger">D</button>';
const room=bar.querySelector('.held');
check(getComputedStyle(room).display==='none'&&box(room).width===0,'an absent Paste still takes room');
const entry=files.aRow({...row('frame_0001.exr'),changed:'1762900000'});list.append(entry);
check(getComputedStyle(entry.querySelector('.when')).fontVariantNumeric.includes('tabular-nums'),'Changed has uneven digits (finding 27)');
const edit={kind:'rename',path:[1],was:'frame_0001.exr',typed:'frame_0001.exr',refused:null,refusal:null};
files.arrange(host,list,{headers,toolbar:{rename:'Rename'},listing:{is:'rows',rows:[]}},edit);
files.theListIsDrawn({headers:{...headers,a_folder:'Folder'},folder:{shown:'/a',bytes:[47,97]},listing:{is:'rows',rows:[]}});
const renaming=files.anEditingRow({...row('frame_0001.exr'),changed:'1762900000'});list.append(renaming);
const cells=[...renaming.querySelectorAll('.fmeta')].map(one=>one.textContent);
check(cells.length===3&&cells[1]==='2 MB'&&cells[2]!=='—','a row being renamed reads '+JSON.stringify(cells)+' (finding 28)');
const made=files.anEditingRow(null);list.append(made);
const kind=made.querySelector('.fmeta.kind');
check(kind&&kind.textContent==='Folder','a new folder\'s Kind reads '+JSON.stringify(kind&&kind.textContent)+' (finding 28)');
"#);
}

#[test]
fn ui29_a_folder_read_again_is_covered_where_the_list_is_seen() {
    draw("UI-29", (1280, 600), r#"
list.style.height='350px';list.style.flex='none';
files.arrange(host,list,null,null);
const rows=Array.from({length:60},(_,i)=>({...row('file_'+i),path:{shown:'/a/file_'+i,bytes:[i]}}));
const folder={shown:'/a',bytes:[47,97]};
files.theListIsDrawn({headers,folder,listing:{is:'rows',rows}});
list.scrollTop=900;
files.theListIsDrawn({headers,folder,listing:{is:'being-read',said:words('Reading…')}});
const cover=list.querySelector('.fwait');
check(cover,'no cover');
check(cover&&box(cover).top<=box(list).top+1&&box(cover).bottom>=box(list).bottom-1,'the cover spans '+(cover?Math.round(box(cover).top)+' to '+Math.round(box(cover).bottom):'nothing')+' where the list shows '+Math.round(box(list).top)+' to '+Math.round(box(list).bottom));
"#);
}

#[test]
fn ui30_ui46_render_settings_fields_are_one_height() {
    draw("UI-30", (1180, 400), r#"
host.style.display='none';
const foot=document.createElement('div');foot.className='sfoot';foot.style.width='1000px';document.body.prepend(foot);
foot.innerHTML='<div class="field"><label>Name this job</label><input type="text" class="fake" value="Kitchen — final"><span class="fnote">Shows in the queue</span></div>';
const name=foot.querySelector('input.fake');
const set=document.createElement('div');set.className='set';set.innerHTML='<span class="k">Samples</span><input type="text" class="fld w-num mono" value="512">';document.body.prepend(set);
const field=set.querySelector('input');
check(Math.abs(box(name).height-box(field).height)<0.5,'the job name field is '+box(name).height+' high and a field '+box(field).height);
check(getComputedStyle(name).color===getComputedStyle(document.body).color,'the typed name is not in ordinary ink: '+getComputedStyle(name).color);
const greyed=document.createElement('div');greyed.className='set';greyed.innerHTML='<span class="k">Samples</span><span class="fld w-num mono"></span>';document.body.prepend(greyed);
check(Math.abs(box(greyed).height-box(set).height)<0.5,'a greyed row is '+box(greyed).height+' high against '+box(set).height+' (finding 46)');
"#);
}

#[test]
fn ui31_ui50_the_minutes_row_and_word_match_the_others() {
    draw_keeping("UI-31", (1280, 800), &[], &format!("{TELEGRAM}{}", r#"
const sec=await theTelegram(700,{...on,theDefaultIs:'minutes'});
const rows=[...sec.querySelectorAll('.fmt.choice3')].filter(r=>box(r).height>0);
// **The minutes field grows neither its name nor its row.** A description
// wraps where the face is wide (Linux's, hosted run 43727887590: the third
// choice's took two lines at 700), as the drawing lets it, so a row is
// measured against its own tallest part: every name is one height, and
// every row is that part plus the same padding. Where the descriptions all
// take one line, the five rows are one height, as before.
const part=(r,which)=>box(r.querySelector(which)).height;
const names=rows.map(r=>Math.round(part(r,'.fmn')));
check(rows.length===5&&new Set(names).size===1,'the five names are '+names.join(', ')+' high');
const over=rows.map(r=>Math.round(box(r).height-Math.max(part(r,'.fmn'),part(r,'.fmw'))));
check(new Set(over).size===1,'the five choices are '+over.join(', ')+' taller than their tallest part');
const oneLine=Math.min(...rows.map(r=>part(r,'.fmw')));
const heights=rows.filter(r=>part(r,'.fmw')<oneLine+1).map(r=>Math.round(box(r).height));
check(heights.length>=4&&new Set(heights).size===1,'the choices with one line of description are '+heights.join(', ')+' high');
const line=document.createElement('div');line.className='sftg';line.innerHTML='<input class="fld w-frame mono" value="5"><span class="hintl">minutes</span>';document.body.append(line);
const word=line.querySelector('.hintl');
check(getComputedStyle(word).fontSize==='11.5px','the word minutes is '+getComputedStyle(word).fontSize+' outside Render Settings\' foot (finding 50)');
"#));
}

#[test]
fn ui32_ui35_ui36_the_preview_under_the_frame_row_holds_still() {
    draw("UI-32", (1180, 500), r#"
host.style.display='none';
const side=document.createElement('aside');side.className='qdside';side.style.width='234px';document.body.prepend(side);
side.innerHTML='<div class="stepper pvstep"><span class="pvarrows"><button type="button" class="sb" data-pvgo="-1">‹</button><label class="sn pvframe">Frame <input class="num mono" value="147"></label><button type="button" class="sb" data-pvgo="1">›</button></span><button type="button" class="mini" data-pvlatest>Show latest</button></div>'
 +'<div class="pvline"><p class="pverror" hidden>Frame 9 is not available.</p><p class="pvshown">Showing frame 147</p></div>'
 +'<div class="pvvlrow"><span class="sn">View Layer</span><span class="pick pvvl"><button type="button" class="pkb">Interior</button></span></div>'
 +'<div class="pvvlrow"><span class="sn">View Layer</span><span class="pvone">Interior</span></div><p class="bar-note">Not colour-accurate.</p>';
const [several,alone]=side.querySelectorAll('.pvvlrow');
check(Math.abs(box(several).height-box(alone).height)<0.5,'one View Layer\'s row is '+box(alone).height+' high, the dropdown\'s '+box(several).height);
const note=side.querySelector('.bar-note');const at=box(note).top;
side.querySelector('.pverror').hidden=false;
check(Math.abs(box(note).top-at)<0.5,'a refused frame number moved what is below by '+Math.round(box(note).top-at));
const latest=side.querySelector('[data-pvlatest]'), arrows=side.querySelector('.pvarrows');
check(box(latest).top===box(arrows).top||Math.abs(box(latest).left-box(side).left)<0.5,'Show latest dropped under the arrows '+Math.round(box(latest).left-box(side).left)+' pixels in (finding 35)');
const input=side.querySelector('.pvframe input'), arrow=side.querySelector('.sb');
check(Math.abs(box(input).height-box(arrow).height)<0.5&&getComputedStyle(input).borderTopLeftRadius!=='0px','the frame field is not drawn as Smoozy\'s fields are (finding 36)');
"#);
}

#[test]
fn ui33_ui34_a_connection_line_moves_nothing() {
    draw("UI-33", (1180, 500), r#"
host.style.display='none';
const head=document.createElement('div');head.className='mhead';head.style.width='900px';document.body.prepend(head);
head.innerHTML='<div class="mtop"><h1>Night box</h1></div><p class="mconnectnote" hidden>Could not connect to Night box.</p><div class="hw"><span>1 × RTX 4090</span></div><div class="tabs"><button type="button" class="tab">Files</button></div>';
const tabs=head.querySelector('.tabs');const at=box(tabs).top;
head.querySelector('.mconnectnote').hidden=false;
check(Math.abs(box(tabs).top-at)<0.5,'a line about the connection pushed the page down '+Math.round(box(tabs).top-at)+' pixels');
"#);
}

#[test]
fn ui38_ui39_ui40_working_and_unavailable_controls_look_one_way() {
    draw("UI-38", (1180, 400), r#"
import {theFailureShape, EXPANDED} from './the-failure-shape.js';
host.style.display='none';
const holder=document.createElement('div');holder.style.width='800px';document.body.prepend(holder);
const btn=document.createElement('button');btn.className='btn';btn.textContent='Install';btn.disabled=true;holder.append(btn);
check(getComputedStyle(btn).opacity==='0.45','a filled button that cannot be pressed looks live (finding 38)');
const go=document.createElement('button');go.id='stgbotgo';go.className='btn uway';go.disabled=true;go.innerHTML='<span class="uwl">Check bot</span><i class="spin"></i>';holder.append(go);
check(getComputedStyle(go).opacity==='1','Check bot fades while it works (finding 38)');
const spins=[['qst','<span class="qst">Submitting…<i class="spin"></i></span>'],['rdline','<div class="sub rdline"><i class="spin"></i>Reading the file</div>']].map(([k,html])=>{const d=document.createElement('div');d.innerHTML=html;holder.append(d);const s=d.querySelector('.spin');return Math.round(box(s).width)+'/'+getComputedStyle(s).verticalAlign+'/'+(parseFloat(getComputedStyle(s).marginLeft)+parseFloat(getComputedStyle(s).marginRight));});
check(new Set(spins).size===1,'the turning marks differ: '+spins.join(' against ')+' (finding 39)');
const shape=theFailureShape({sentence:'Could not reach the server.',kind:'condition',controls:[{is:'try-again',label:'Try again',act:'a'},{is:'raw-text',label:'Blender output',act:'b'}],room:EXPANDED});holder.append(shape);
const [again,words]=shape.querySelectorAll('.failure-acts > button');
check(again&&words&&Math.abs(box(again).height-box(words).height)<0.5,'Try again is '+(again&&box(again).height)+' high beside '+(words&&box(words).height)+' (finding 40)');
const said=shape.querySelector('.failure-said b')||shape.querySelector('b');
check(again&&said&&Math.abs(box(again).left-box(said).left)<1,'the controls start '+(again&&said?Math.round(box(again).left-box(said).left):'?')+' pixels from the sentence\'s words (finding 40)');
"#);
}

#[test]
fn ui45_ui47_ui49_ui53_controls_and_answers_keep_their_lines() {
    draw("UI-45", (1180, 500), r#"
host.style.display='none';
const col=document.createElement('div');col.style.width='900px';document.body.prepend(col);
const row=document.createElement('div');row.className='stgrow';row.innerHTML='<button type="button" class="btn quiet holds" data-held="Cancelling…">Cancel setup</button><button type="button" class="btn quiet">Abandon setup</button>';col.append(row);
const [cancel,next]=row.children;const at=box(next).left;cancel.textContent='Cancelling…';cancel.dataset.held='Cancel setup';
check(Math.abs(box(next).left-at)<0.5,'the control beside Cancel setup moved '+Math.round(box(next).left-at)+' pixels as it read Cancelling… (finding 45)');
const log=document.createElement('div');log.className='log';log.innerHTML='<span class="qlines mono"><span>a line</span></span><button type="button">Server output</button>';col.append(log);
const mini=document.createElement('button');mini.className='mini';mini.textContent='Server output';col.append(mini);
check(Math.abs(box(log.querySelector('button')).height-box(mini).height)<0.5,'Server output is '+box(log.querySelector('button')).height+' high beside the window and '+box(mini).height+' after the run (finding 45)');
const foot=document.createElement('div');foot.className='sfoot';foot.style.width='640px';foot.innerHTML='<div class="so sfl2"><span class="swline"><button type="button" class="sws"><i></i></button><span>Render one frame first</span></span><p class="alertnote" data-box="submit-answer">Not submitted. The server stopped answering while the job was being sent, and nothing was started on it; try again when it answers.</p></div>';col.append(foot);
const answer=foot.querySelector('[data-box="submit-answer"]'), second=foot.querySelector('.sfl2');
const withIt=box(second).height;answer.hidden=true;const without=box(second).height;answer.hidden=false;
check(Math.abs(withIt-without)<0.5,'a long refusal makes line 2 '+Math.round(withIt-without)+' pixels taller (finding 47)');
const line=(withStop)=>{const p=document.createElement('p');p.className='sub ckline';p.innerHTML='<i class="spin"></i>Searching your folders — 3 of 4 done'+(withStop?' · <button type="button" class="mini inl">Stop</button>':'');col.append(p);return box(p).height;};
check(Math.abs(line(true)-line(false))<0.5,'Stop makes its line '+(line(true)-line(false))+' pixels taller (finding 49)');
const named=(field)=>{const r=document.createElement('div');r.className='svrow';r.innerHTML='<span class="svmain"><span class="svname"><span class="badge b1"></span>'+(field?'<input class="fld w-list" value="Night box">':'<bdi>Night box</bdi>')+'</span></span>';col.append(r);return box(r).height;};
check(Math.abs(named(true)-named(false))<0.5,'renaming makes the row '+(named(true)-named(false))+' pixels taller (finding 53)');
"#);
}

#[test]
fn ui54_ui56_ui57_ui58_scroll_room_sort_marks_and_a_refused_name() {
    draw_with_scrollbars("UI-54", (1280, 600), &[], r#"
const rail=document.createElement('nav');rail.className='rail';rail.style.cssText='width:200px;height:260px';
rail.innerHTML='<div class="rsec"><div class="rhd"><span>Servers</span></div><div class="rail-servers-actions"><button class="item">All servers</button><button class="item rail-add-server">+</button></div></div><div class="rdiv"></div><div class="rsec"><button class="item">Queue</button></div>';
document.body.prepend(rail);
const [sec, divider, fixed]=rail.children, pair=sec.querySelector('.rail-servers-actions');
const scroller=document.createElement('style');scroller.textContent='.rail .rsec::-webkit-scrollbar { width: 12px; }';document.head.append(scroller);
const spaces=(section, row)=>[box(row).left-box(section).left, box(section).right-box(row).right];
const symmetric=([left,right])=>Math.abs(left-right)<0.5;
check(symmetric(spaces(sec,pair)), 'All servers has unequal insets with no servers');
check(Math.abs(box(divider).top-box(pair).bottom-13)<0.5, 'the empty sidebar keeps space for a server');
const server=document.createElement('button');server.className='item server-item';server.textContent='Server';
sec.append(server);sec.classList.add('rail-has-servers');
check(sec.scrollHeight===sec.clientHeight && symmetric(spaces(sec,pair)), 'the sidebar reserves scrollbar space with one server that fits');
for(let at=0;at<12;at++) sec.append(server.cloneNode(true));
check(sec.scrollHeight>sec.clientHeight && sec.offsetWidth-sec.clientWidth===12, 'the overflowing server section lacks a classic scrollbar');
check(symmetric(spaces(fixed,fixed.firstChild)), 'the fixed sidebar section has unequal insets');
while(sec.lastElementChild!==pair) sec.lastElementChild.remove();
sec.classList.remove('rail-has-servers');
check(symmetric(spaces(sec,pair)), 'scrollbar space stayed after the servers were removed');
check(getComputedStyle(list).scrollbarGutter.startsWith('stable'),'Files\' list keeps no scroll bar\'s room (finding 56)');
const crumbs=document.createElement('div');crumbs.className='crumbs';host.prepend(crumbs);
check(getComputedStyle(crumbs).scrollbarWidth==='none','the path draws a sideways scroll bar (finding 56)');
const head=document.createElement('div');head.className='frow fhead';list.append(head);
const sort=(marked)=>{const b=document.createElement('button');b.className='sortb r';b.textContent='Size';if(marked){const m=document.createElement('span');m.className='smark';m.textContent=' ▲';b.append(m);}head.append(b);
 const r=document.createRange();r.selectNodeContents(b.firstChild);const right=r.getBoundingClientRect().right-box(b).right;b.remove();return right;};
check(Math.abs(sort(true)-sort(false))<0.5,'Size moves '+Math.round(sort(false)-sort(true))+' pixels left when sorted (finding 57)');
const name=document.createElement('span');name.className='fname';name.innerHTML='<input class="fld bad" value="kitchen">';list.append(name);
check(getComputedStyle(name.firstChild).fontWeight!=='600','a refused name turns bold (finding 58)');
"#);
}

#[test]
fn ui59_ui60_ui63_ui64_offers_forms_menus_and_notes_are_one_look() {
    draw("UI-59", (1280, 600), r#"
files.arrange(host,list,null,null);
files.theListingIsDrawn({headers,listing:{is:'the-folder-was-not-read',said:words('Could not read this folder.'),refusal:{the_offer:'Retry with admin access',retry:'r'}}});
const offer=list.querySelector('.fwb button');
check(offer&&getComputedStyle(offer).borderTopWidth==='0px','the whole list\'s offer is a bordered button where a row\'s is a link (finding 59)');
const form=document.createElement('div');form.className='ky-form';form.style.width='480px';document.body.prepend(form);
form.innerHTML='<label class="ky-fl">Key type</label><span class="ky-fi"><span class="rads"><span class="rad on"><i></i>ed25519</span><span class="rad"><i></i>ecdsa</span></span></span>';
const label=form.querySelector('.ky-fl'), first=form.querySelector('.rad');
const baseline=(e)=>{const r=document.createRange();r.selectNodeContents(e);const rs=[...r.getClientRects()].filter(x=>x.width>0);return rs.length?rs[0].bottom:0;};
check(Math.abs(baseline(label)-baseline(first))<2,'the label sits '+Math.round(baseline(label)-baseline(first))+' pixels below its first choice (finding 60)');
const bar=document.createElement('div');bar.className='mb';bar.innerHTML='<div class="ctx"><button type="button" class="hd off" disabled>File</button></div>';document.body.append(bar);
const menu=document.createElement('div');menu.className='ctx';document.body.append(menu);
check(Math.abs(box(bar.firstChild).width-box(menu).width)<0.5,'the window\'s menu is '+box(bar.firstChild).width+' wide, a right-click menu '+box(menu).width+' (finding 63)');
check(getComputedStyle(bar.querySelector('.hd')).cursor!=='not-allowed','the menu\'s headings show the not-allowed pointer (finding 63)');
const note=document.createElement('p');note.className='hunread';note.textContent='2 rows would not read back.';document.body.append(note);
check(getComputedStyle(note).marginLeft==='22px'&&getComputedStyle(note).fontSize==='11.5px','the note is '+getComputedStyle(note).marginLeft+' in at '+getComputedStyle(note).fontSize+' (finding 64)');
"#);
}

#[test]
fn ui_the_small_ones_hold_their_places() {
    draw("UI-small", (1180, 500), r#"
host.style.display='none';
const col=document.createElement('div');col.style.width='420px';document.body.prepend(col);
const row=document.createElement('button');row.className='qrow';row.innerHTML='<span class="qgrip"></span><span class="qn">cloth</span><span class="qst run">Rendering</span><span class="qbars"><span class="qbar"><i></i></span></span>';col.append(row);
const base=(e)=>{const r=document.createRange();r.selectNodeContents(e);return [...r.getClientRects()].filter(x=>x.width>0)[0].bottom;};
check(Math.abs(base(row.querySelector('.qn'))-base(row.querySelector('.qst')))<1.5,'the state sits off its name\'s line');
check(Math.abs(box(row.querySelector('.qbars')).left-box(row.querySelector('.qn')).left)<0.5,'the bars start '+Math.round(box(row.querySelector('.qn')).left-box(row.querySelector('.qbars')).left)+' pixels left of the name');
const folded=(at)=>{const h=document.createElement('span');h.className='qm2 shut';h.innerHTML='<span class="qmn">cloth</span><span class="bar whole"><i></i></span><span><span class="mono">'+at+'</span></span><span>· 2 waiting</span>';col.append(h);const w=box(h.lastElementChild).left-box(h).left;h.remove();return w;};
check(Math.abs(folded('9%')-folded('100%'))<0.5,'what follows the folded percentage moves as it climbs');
const sheet=document.createElement('div');sheet.className='sheet';sheet.style.cssText='position:static;width:600px;height:auto';document.body.prepend(sheet);
const band=document.createElement('div');band.className='agnband';band.innerHTML='<p><b>Submitting again.</b> These are the settings cloth used.</p>';sheet.append(band);
check(Math.abs(box(band).left-box(sheet).left)<1&&getComputedStyle(band).borderTopRightRadius==='0px','the Submitting again band is inset where File not checked yet runs the panel\'s width');
"#);
}

#[test]
fn ui37_the_resume_note_sits_on_the_buttons_middle() {
    draw("UI-37", (1180, 400), r#"
host.style.display='none';
const grp=document.createElement('div');grp.className='qdmain';grp.style.width='600px';document.body.prepend(grp);
grp.innerHTML='<div class="grp"><h3>Render it again</h3><div class="again"><div class="pair"><button type="button" class="btn">Submit again 240 frames</button><button type="button" class="btn quiet">Resume 92 frames</button><p class="bar-note">Frame 300 is past the end.</p></div></div></div>';
const pair=grp.querySelector('.pair'), note=pair.querySelector('.bar-note'), button=pair.querySelector('.quiet');
const middle=(e)=>(box(e).top+box(e).bottom)/2;
check(Math.abs(middle(note)-middle(button))<1,'the note sits '+(middle(note)-middle(button)).toFixed(1)+' pixels below the buttons\' middle');
"#);
}

// The live pass: the paste destination is initially absent; a delete must
// hold only its own paths, including a simultaneous unrelated action.
#[test]
fn live_040_paste_rows_and_unrelated_actions_stay_visible_and_usable() {
    draw("live-040-files", (1000,700), r#"
const enc=s=>Array.from(new TextEncoder().encode(s));
const toolbar={upload:'Upload',download:'Download',new_folder:'New folder',rename:'Rename',cut:'Cut',copy:'Copy',paste:'Paste',delete:'Delete',refresh:'Refresh',render_settings:'Render settings…',check_dependencies:'Check dependencies…',around_an_act:{working:{delete:'Deleting…',move:'Moving…',copy:'Copying…'}}};
const answer={headers,toolbar,unavailable:[],listing:{is:'rows',rows:[]}};
files.arrange(host,list,answer,null);files.liveFolder(enc('/dest'));const tools=document.createElement('div');host.prepend(tools);files.roughTools(tools);files.theToolbarIsDrawn(answer);
const pending=[];window.__TAURI__.core.invoke=(cmd,args)=>new Promise(resolve=>pending.push({cmd,args,resolve}));
files.livePaste('cut');
const moving=files.aFileActRuns('a_paste_is_made',{server:'made-up',into:enc('/dest')},'paste',[enc('/source/a.bin'),enc('/dest'),enc('/dest/a.bin')]);
await Promise.resolve();check(list.textContent.includes('a.binMoving…'),'missing destination row has no Moving status');
files.livePaste('copy');files.thePendingFileActIsDrawn();check(list.textContent.includes('Moving…'),'another clipboard action changed a running move');
files.theListIsDrawn(answer);await Promise.resolve();check(list.textContent.includes('Moving…'),'redraw lost the pending destination');
pending.shift().resolve({is:'done'});await moving;check(!list.querySelector('.fpaste-pending'),'completed move left a temporary row');
const deleting=files.aFileActRuns('a_delete_is_made',{server:'made-up'},'delete',[enc('/old')]);
await Promise.resolve();check(files.aPathIsBusy(enc('/old/a'))&&files.aPathIsBusy(enc('/old'))&&!files.aPathIsBusy(enc('/older')),'delete path boundaries are wrong');
check(!tools.querySelector('[data-file-act="new-folder"]').disabled,'delete locked another folder');
const copy=files.aFileActRuns('a_paste_is_made',{server:'made-up',into:enc('/dest')},'paste',[enc('/elsewhere/b.bin'),enc('/dest'),enc('/dest/b.bin')]);
await Promise.resolve();check(pending.length===2,'delete blocked an unrelated action');check(list.textContent.includes('b.binCopying…'),'copy has no destination status');
await files.aFileActRuns('a_delete_is_made',{server:'made-up'},'delete',[enc('/old/a')]);check(pending.length===2,'overlapping delete started twice');
pending.pop().resolve({is:'done'});await copy;check(files.aPathIsBusy(enc('/old/a')),'copy completion cleared the delete');
pending.pop().resolve({is:'done'});await deleting;check(!files.aPathIsBusy(enc('/old/a')),'delete stayed locked');
files.liveFolder(enc('/'));
const existing=document.createElement('div');existing.className='frow';const existingName=document.createElement('span');existingName.className='fname';existingName.textContent='unrelated';existing.append(existingName);list.append(existing);files.roughPath(existing,enc('/unrelated'));
const rootPaste=files.aFileActRuns('a_paste_is_made',{server:'made-up',into:enc('/')},'paste',[enc('/from/c.bin'),enc('/'),enc('/c.bin')]);await Promise.resolve();
check(list.textContent.includes('c.binCopying…'),'root paste has no destination row');check(!existing.classList.contains('file-act-busy')&&!existing.querySelector('.fpending'),'paste labelled an unrelated row');
pending.pop().resolve({is:'done'});await rootPaste;
const edit={kind:'new-folder',typed:'keep typing',path:null,was:null,refused:null};files.arrange(host,list,answer,edit);files.theListIsDrawn(answer);
files.theActIsAnsweredOn('made-up')({is:'done'});check(list.querySelector('input.fedit')?.value==='keep typing','another action ending discarded the typed name');

"#);
}

// Design's 0.4.0 rough notes: page rules and real controls in both themes.
#[test]
fn rough_040_toolbar_actions_stop_and_group_progress() {
    draw_keeping("rough-040-files", (900, 700), &["the-dependency-check.js"], r#"
import * as checkPage from './the-dependency-check.js';
const tool = document.createElement('div'); host.prepend(tool);
const answer = {toolbar:{upload:'Upload',download:'Download',new_folder:'New folder',rename:'Rename',cut:'Cut',copy:'Copy',delete:'Delete',refresh:'Refresh',render_settings:'Render settings…',check_dependencies:'Check dependencies…',the_blend_pair:true,around_an_act:{working:{delete:'Deleting…'}}},unavailable:[],listing:{is:'rows',rows:[]}};
files.arrange(host,list,answer,null); files.roughTools(tool);
files.theToolbarIsDrawn(answer);
check(!tool.querySelector('.held'),'Paste left empty space');
for(const b of tool.querySelectorAll('.mini')) check(b.scrollWidth<=b.clientWidth+1,'a toolbar label was cut');
let done; let calls=0;
window.__TAURI__.core.invoke=(command)=>{calls++;return new Promise(resolve=>{done=resolve;});};
const row=document.createElement('div'); row.className='frow'; const name=document.createElement('span'); name.className='fname'; row.append(name); list.append(row); files.roughPath(row,[47,97]);
const first=files.aFileActRuns('a_delete_is_made',{server:'made-up',victims:[[47,97]]},'delete',[[47,97]]);
files.aFileActRuns('a_delete_is_made',{server:'made-up',victims:[[47,97]]},'delete',[[47,97]]);
await Promise.resolve(); check(calls===1,'a second press started the action twice');
check(row.textContent.includes('Deleting…'),'the affected row is silent');
check(!!tool.querySelector('.uway'),'the pressed control is not working');
files.roughServer('other');files.thePendingFileActIsDrawn();check(!tool.querySelector('.uway'),'work leaked to another server');
files.roughServer('made-up');files.thePendingFileActIsDrawn();check(!!tool.querySelector('.uway'),'returning forgot the pending action');
done({is:'done'}); await first;
check(!row.querySelector('.fpending'),'row stayed busy after completion');
check(!tool.querySelector('.uway'),'control stayed busy after completion');
window.__TAURI__.core.invoke=()=>Promise.reject(new Error('test failure'));
await files.aFileActRuns('a_delete_is_made',{server:'made-up'},'delete',[[47,97]]).catch(()=>{});
check(!row.querySelector('.fpending')&&!tool.querySelector('.uway'),'failure left the action busy');
const requests=[]; window.__TAURI__.core.invoke=async(command,args)=>{requests.push({command,args});};
files.theUploadLineIsDrawn({said:words('Uploading'),bar:{max:10,value:4},requests:['first','second'],stop_labels:[words('Stop upload 1'),words('Stop upload 2')]});
const stops=host.querySelectorAll('.fupload-head button'); check(stops.length===2,'a grouped upload has no separate stops');
stops[0].click(); await Promise.resolve(); check(requests[0]?.command==='an_act_on_transfers'&&requests[0]?.args.request==='first','the small cross did not take Transfers Stop');
const group={which:'missing',heading:'Missing',colour:'bad',folded:false,how_many:words('1'),rows:[]};
const held={foldedOpen:{}}; const folded=checkPage.aFoldedGroup('made-up',{},held,group);
check(folded.tagName==='DETAILS'&&folded.open,'Missing did not start open'); folded.open=false;folded.dispatchEvent(new Event('toggle'));
check(!checkPage.aFoldedGroup('made-up',{},held,group).open,'a redraw forgot the collapsed group');
held.rows=document.createElement('div');const current=checkPage.aFoldedGroup('made-up',{},held,group);held.rows.append(current);folded.open=true;folded.dispatchEvent(new Event('toggle'));
check(!checkPage.aFoldedGroup('made-up',{},held,group).open,'an old header undid the collapsed choice');
const dep=checkPage.aRow('made-up',{the_table:{adds_a_row_with:'meta'}},{at:'0',name:'texture.png',the_file_says:'texture.png',kind:words('Image'),location:words('/textures'),notes:[{said:words('Uploading'),colour:'busy'}],more:'More',more_items:[],upload_progress:{value:4,max:10}});
host.appendChild(dep);
check(dep.querySelector('progress')?.value===4&&dep.textContent.includes('40%'),'the dependency row has no byte progress');
const height=parseFloat(getComputedStyle(dep.querySelector('progress')).height);check(height>0&&height<5,'the dependency bar is not thin');
const keptBar=dep.querySelector('progress'), keptMore=dep.querySelector('.more');
const rowHost=document.createElement('div');dep.replaceWith(rowHost);rowHost.append(dep);
checkPage.theProgressesAreDrawn({rows:rowHost},{rows:[{at:'0',bar:{value:7,max:10}}],the_sends_stand:'m'});
check(dep.querySelector('progress')===keptBar&&dep.querySelector('.more')===keptMore&&dep.textContent.includes('70%'),'byte reports replaced controls or lost progress');
check(dep.querySelector('progress').getAttribute('aria-label')==='texture.png','a byte report lost the bar\'s name');
checkPage.theProgressesAreDrawn({rows:rowHost},{rows:[],the_sends_stand:'m'});
check(!dep.querySelector('progress')&&dep.querySelector('.more')===keptMore,'a row with no bar kept its bar');

"#);
}

#[test]
fn rough_040_connection_width_and_focus_groups() {
    draw_keeping("rough-040-focus", (900, 700), &["servers.js"], r#"
import * as serverPage from './servers.js';
import './the-tab-key.js';
const heading=document.createElement('div');heading.className='mtop';host.append(heading);
const button=serverPage.theConnectControl({the_connection:{label:'Connected',on_hover:'Disconnect',act:'disconnect'}},{});heading.append(button);
const width=box(button).width; button.dispatchEvent(new Event('mouseenter'));check(Math.abs(box(button).width-width)<.1,'hover changed the width');
// From 2026-12-17 (UI review M-1) the server's own heading holds the list's
// button width in every state, so nothing beside it moves on a connect; until
// then it kept the control's own width.
check(Math.abs(width-150)<1,'the heading control is '+width+', not the list\'s 150');
// From the All servers redesign (2026-12-06) the list's control fills the
// button column, one width on every row and in every state.
const section=document.createElement('section');section.className='as-sec';host.append(section);
const serverRow=document.createElement('div');serverRow.className='svrow';section.append(serverRow);
const serverActions=document.createElement('span');serverActions.className='svacts';serverRow.append(serverActions);
const rowButton=serverPage.theConnectControl({the_connection:{label:'Connected',on_hover:'Disconnect',act:'disconnect'}},{});serverActions.append(rowButton);
const rowWidth=box(rowButton).width; check(Math.abs(rowWidth-150)<1,'the list\'s control is '+rowWidth+', not the button column\'s 150');
rowButton.dispatchEvent(new Event('mouseenter'));check(Math.abs(box(rowButton).width-rowWidth)<.1,'hover changed the list control\'s width');
for(const [holderClass, buttonClass] of [['shead','collapse'],['lwords','lcopy mini']]) {
 const holder=document.createElement('div');holder.className=holderClass;holder.style.cssText='position:relative;min-height:70px;width:350px';host.append(holder);
 const corner=document.createElement('button');corner.className=buttonClass;corner.textContent='Close';holder.append(corner);const before=box(corner);corner.focus();
 check(getComputedStyle(corner).position==='absolute','focus moved '+buttonClass+' out of its corner');
 check(Math.abs(box(corner).left-before.left)<.1&&Math.abs(box(corner).top-before.top)<.1,'focus changed the position of '+buttonClass);
}
for(const group of ['seg','tabs','mhead','ftools','svacts','acts','rads','band','btns']){
 const wrap=document.createElement('div');wrap.className=group;host.append(wrap);
 const first=document.createElement('button');first.textContent='Files on this server';const next=document.createElement('button');next.textContent='Files on your computer';wrap.append(first,next);first.focus();
 const style=getComputedStyle(first);check(Number(style.zIndex)>0,group+' focus can be covered by its neighbour');
 check(parseFloat(style.outlineOffset)<=0,group+' focus can be clipped');
}
const primary=document.createElement('button');primary.className='btn';primary.textContent='Add';host.append(primary);primary.focus();
const style=getComputedStyle(primary);
check(style.outlineColor===style.color&&style.outlineColor!==style.backgroundColor&&parseFloat(style.outlineOffset)<0,'the filled button has no contrasting ring inside its edge');
check(style.cursor==='default'&&getComputedStyle(button).cursor==='default','an action shows a hand cursor');
const field=document.createElement('input');host.append(field);
check(getComputedStyle(field).cursor==='text','a field has no text cursor');
field.readOnly=true;
check(getComputedStyle(field).cursor==='default','a read-only field has a text cursor');
const unavailable=document.createElement('button');unavailable.setAttribute('aria-disabled','true');unavailable.textContent='Unavailable';
host.insertBefore(unavailable,field);
primary.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true,cancelable:true}));
check(document.activeElement===field,'Tab landed on a control that cannot act');
"#);
}

#[test]
fn rough_040_minimum_keeps_names_and_whole_summary() {
    draw("rough-040-minimum", (900, 560), r#"
host.textContent='';
const app=document.createElement('div');app.className='app';app.dataset.narrow='s1 s2 s3';app.style.cssText='width:100%;height:100%;grid-template-rows:minmax(0,1fr)';host.append(app);
app.innerHTML='<div class="body"><nav class="rail"><button class="item"><span class="lbl">All servers</span></button></nav><main class="main"><div class="files"><div class="flist"></div></div><div class="strip"><span class="t">Dependencies</span><span class="d">2 failed, 2.0 MB · 3 missing · 1 not verified, 1.0 MB · 344 files to upload, 2.2 GB · 1 file already on the server, 128 MB.</span><span class="open">Open</span></div></main></div>';
const browser=app.querySelector('.files'), rows=browser.querySelector('.flist'), toolbar=document.createElement('div');browser.prepend(toolbar);
const answer={toolbar:{upload:'Upload',download:'Download',new_folder:'New folder',rename:'Rename',cut:'Cut',copy:'Copy',delete:'Delete',refresh:'Refresh',render_settings:'Render settings…',check_dependencies:'Check dependencies…',the_blend_pair:true},unavailable:[],listing:{is:'rows',rows:[]}};
files.arrange(browser,rows,answer,null);files.roughTools(toolbar);files.theToolbarIsDrawn(answer);
const label=app.querySelector('.rail .lbl');check(getComputedStyle(label).display!=='none'&&label.clientWidth>=label.scrollWidth,'the minimum hides or squashes the rail name');
for(const b of toolbar.querySelectorAll('button')) check(box(b).left>=box(browser).left&&box(b).right<=box(browser).right+1&&(!b.classList.contains('mini')||b.clientWidth>=b.scrollWidth-1),'the minimum cuts a toolbar label');
const summary=app.querySelector('.strip .d');check(getComputedStyle(summary).whiteSpace==='normal'&&summary.scrollWidth<=summary.clientWidth+1,'the collapsed summary is cut');
"#);
}

/// **The smaller window, 2026-12-06** (Design/Whole app, *The smaller
/// window*; Desktop app and delivery P11b as changed that day). At the new
/// minimum, 740 × 560, the rail is the fourth step's rail of icons, drawn by
/// the real `web/the-rail.js`: All servers and its **+** are two separate
/// buttons, the + under the icon with its own focus outline and its own
/// hover rule; each server is its badge with its dots inside its row; a
/// selected row and a menu's outline both show. The Files toolbar keeps every
/// label whole and the collapsed summary wraps, as the 0.4.0 rough notes
/// asked. In both themes.
#[test]
fn the_smaller_window_reaches_the_rail_of_icons_and_keeps_the_plus_apart() {
    // The rail's answer is in place before `web/the-rail.js` asks for it, which
    // it does as it loads: a module loaded later by `import()` races Chrome's
    // virtual clock (see `draw_in_mode`).
    let answer = r#"{the_rails_own_name:'Places',the_servers_heading:'Servers',add_a_server:'Add a server',opens_at:'serversview',places:[{place:'serversview',name:'All servers',section:0,count:'2',mark:null},{place:'queueview',name:'Queue',section:1,count:null,mark:{on:true,hover:'A job needs your answer'}},{place:'historyview',name:'History',section:1,count:null,mark:null},{place:'transfersview',name:'Transfers',section:1,count:null,mark:null},{place:'stgview',name:'Settings',section:2,count:null,mark:null}],servers:[{server:'one',name:'RunPod 4090',badge:'b1',away:false,dot:{rendering:true,reconnecting:false,said:'Rendering'},activities:[{kind:'upload',said:'Uploading'},{kind:'download',said:'Downloading'}],paused:null},{server:'two',name:'Vast 5060',badge:'b2',away:false,dot:{rendering:false,reconnecting:false,said:'Connected'},activities:[],paused:null}]}"#;
    let first = format!("const rail={answer};window.__TAURI__.core.invoke=(command)=>new Promise(done=>setTimeout(()=>done(command==='the_rail'?rail:command==='the_pane_layout'?{{seams:[]}}:null),0));")
        .replace('%', "%25").replace('#', "%23");
    let script = format!("import \"data:text/javascript,{first}\";\nimport './the-rail.js';\n{}", r#"
host.textContent='';
const shell=document.createElement('div');shell.className='app';shell.dataset.narrow='s1 s2 s3 s4';shell.style.cssText='width:100%;height:100%;grid-template-rows:minmax(0,1fr)';host.append(shell);
const pane=document.createElement('div');pane.className='pane';pane.id='pane';shell.append(pane);
for (let wait=0; wait<50 && !document.querySelector('.rail .server-item'); wait++) await new Promise(r=>setTimeout(r,10));
const nav=document.querySelector('.rail');
check(!!nav,'the real rail was not drawn');
if (nav) {
 check(Math.abs(box(nav).width-52)<0.5,'the rail is '+box(nav).width+' wide, not the fourth step\'s 52');
 check([...nav.querySelectorAll('.item .lbl')].every(l=>box(l).width<=1),'a rail row still shows its name');
 const pair=nav.querySelector('.rail-servers-actions'), all=pair.firstElementChild, plus=pair.querySelector('.rail-add-server');
 const a=box(all), p=box(plus);
 check(p.top>=a.bottom-0.5,'the + is not under All servers: '+JSON.stringify([a,p]));
 check(p.width>=28&&p.height>=28,'the + is '+p.width+' by '+p.height+', too small to press');
 check(p.left>=box(nav).left&&p.right<=box(nav).right,'the + leaves the rail');
 const icon=box(all.querySelector('svg')), mark=box(plus.querySelector('svg'));
 check(Math.abs((icon.left+icon.right)/2-(mark.left+mark.right)/2)<1,'the + is not centred under the All servers icon');
 check(mark.top>=a.bottom,'the + overlaps the All servers icon');
 check(plus.matches('.item')&&getComputedStyle(pair).overflow==='visible'&&getComputedStyle(plus).overflow==='visible','the + clips its focus outline');
 const rows=[...nav.querySelectorAll('.server-item')];
 check(rows.length===2,'the rail has '+rows.length+' server rows');
 for (const row of rows) {
  const r=box(row), badge=box(row.querySelector('.badge'));
  check(Math.abs((badge.left+badge.right)/2-(r.left+r.right)/2)<1,row.title+'\'s badge is off centre');
  for (const dot of row.querySelectorAll('.rstatus')) { const d=box(dot); check(d.top>=r.top&&d.left>=r.left&&d.right<=r.right&&d.bottom<=r.bottom,row.title+'\'s dot leaves its row'); }
 }
 check(box(rows[0]).top>=p.bottom,'the first server overlaps the +');
 rows[1].setAttribute('aria-current','true');
 check(getComputedStyle(rows[1]).backgroundColor!==getComputedStyle(rows[0]).backgroundColor,'the selected server row has no fill');
 rows[0].classList.add('ctx-target');
 const outline=getComputedStyle(rows[0],'::after');
 check(outline.borderTopStyle==='solid'&&parseFloat(outline.borderTopWidth)>0,'a menu\'s row has no outline');
}
const main=document.querySelector('.main');
const expectedMain=box(shell).width-52;
check(!!main&&Math.abs(box(main).width-expectedMain)<1&&box(main).width>=670,'the main pane is '+(main&&box(main).width)+' wide at the minimum (shell '+box(shell).width+')');
if (main) {
 main.innerHTML='<div class="files"><div class="flist"></div></div><div class="strip"><span class="t">Dependencies</span><span class="d">2 failed, 2.0 MB · 3 missing · 1 not verified, 1.0 MB · 344 files to upload, 2.2 GB · 1 file already on the server, 128 MB.</span><span class="open">Open</span></div>';
 const browser=main.querySelector('.files'), rows=browser.querySelector('.flist'), toolbar=document.createElement('div');browser.prepend(toolbar);
 const answer={toolbar:{upload:'Upload',download:'Download',new_folder:'New folder',rename:'Rename',cut:'Cut',copy:'Copy',delete:'Delete',refresh:'Refresh',render_settings:'Render settings…',check_dependencies:'Check dependencies…',the_blend_pair:true},unavailable:[],listing:{is:'rows',rows:[]}};
 files.arrange(browser,rows,answer,null);files.roughTools(toolbar);files.theToolbarIsDrawn(answer);
 for(const b of toolbar.querySelectorAll('button')) check(box(b).left>=box(browser).left&&box(b).right<=box(browser).right+1&&(!b.classList.contains('mini')||b.clientWidth>=b.scrollWidth-1),'the minimum cuts a toolbar label');
 const summary=main.querySelector('.strip .d');check(getComputedStyle(summary).whiteSpace==='normal'&&summary.scrollWidth<=summary.clientWidth+1,'the collapsed summary is cut');
}
"#);
    draw_keeping("smaller-window", (740, 560), &["the-rail.js"], &script);
    // The + is an `.item`, so it takes the rail's inside focus outline, and it
    // has a hover fill of its own, darker than the pair's.
    let drawing = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("web/the-drawing.css")).unwrap();
    assert!(drawing.contains(".item:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }"), "the rail's focus outline changed");
    assert!(drawing.contains(".rail .rail-add-server:hover { background: color-mix(in srgb, var(--sel) 86%, var(--ink)); color: var(--ink); }"), "the + lost its own hover");
}

// ── The Creator's notes on the Mac test copy, 2026-11-27: notes 4 and 6 ────
//
// `Audits/Build/The Creator's notes on the Mac test copy, 2026-11-27/`, the
// five screenshots of note 4 and the Finished group of note 6. Each was drawn
// across neighbouring window sizes, since a screenshot's crop is not the
// window; each failed on the page as it stood before (`SMOOZY_UI_SIZE_WEB`
// pointed at a copy of `web/` from before), as `B — what landed.md` records.

/// **Note 4, the first screenshot: Render Settings' foot.** The submitted
/// line's check mark ran into *minutes* beside *Show in Queue*: the line could
/// be squeezed narrower than its mark and its link, which then ran left over
/// Telegram's minutes. It is never narrower than them now: the sentence is cut
/// first, and where line 2 cannot hold the mark and *Show in Queue* the line
/// drops under, right-aligned under Render.
#[test]
fn mac_note_4_the_submitted_line_never_runs_over_minutes() {
    draw_keeping("Mac-4-foot", (1300, 500), &["render-settings.js"], r#"
import * as rs from './render-settings.js';
host.style.display='none';
const shell=app('');
const holder=document.createElement('div');shell.append(holder);
const said={name_this_job:'Name this job',the_job_name:'tiles',where_the_name_shows:'Shown in Queue and History.',download_as_they_render:'Download as it renders',the_download_is_on:true,
 the_format_summary:[{lead:'Into',values:['~/Renders/tiles'],rest:'· All files'}],the_render_control:[{lead:'Render',values:['150'],rest:'frames'}],submitting_is_offered:true,
 render_one_frame_first:'Render one frame first',the_first_frame_is_asked_for:false,the_telegram_line_is_drawn:true,telegram:'Telegram',
 the_reporting_choices:[{value:'everything',said:'Everything'},{value:'minutes',said:'A picture every'},{value:'alerts',said:'Alerts only'}],the_reporting_choice:'minutes',the_reporting_control_reads:'A picture every',
 the_minutes_between_pictures:'2',minutes_between_pictures:'Minutes between pictures',minutes:'minutes'};
for (const server of ['A6000','render-node-with-a-very-long-name-for-the-studio-farm-0042']) {
 rs.roughHeld('s1',{theSubmissionThatWent:{parts:[{lead:'Submitted to',values:[server],rest:'.',the_rest_joins:true}],job:'j1',showInQueue:'Show in Queue'}});
 holder.replaceChildren(rs.theFoot('s1',said));
 const foot=holder.firstChild;
 for (const [marks, from, to] of [['',900,1180],['s1',520,980]]) {
  shell.dataset.narrow=marks;
  for (let width=from; width<=to; width+=20) {
   holder.style.width=width+'px';
   const minutes=[...foot.querySelectorAll('.sftg .hintl')].pop(), sent=foot.querySelector('.rs-sent');
   const tick=sent.querySelector('.rs-tick'), words=sent.querySelector('.rs-words'), link=sent.querySelector('[data-box="show-in-queue"]');
   const at=marks+' '+width+' ('+server.length+' letters)';
   const sameLine=box(tick).top<box(minutes).bottom&&box(tick).bottom>box(minutes).top;
   check(!sameLine||box(tick).left>=box(minutes).right+8,'at '+at+' the check mark starts '+Math.round(box(tick).left-box(minutes).right)+' pixels after minutes');
   check(box(tick).right<=box(words).left+0.5&&box(words).right<=box(link).left+0.5,'at '+at+' the mark, the sentence and Show in Queue overlap');
   check(box(link).right<=box(foot).right-15,'at '+at+' Show in Queue runs past the foot');
   check(link.getClientRects().length===1,'at '+at+' Show in Queue breaks');
   check(box(sent).right>=box(foot.querySelector('[data-box="render"]')).right-0.5,'at '+at+' the line does not end under Render');
  }
 }
 shell.dataset.narrow='';holder.style.width='1180px';
 const words=foot.querySelector('.rs-words');
 if(server==='A6000') check(words.scrollWidth<=words.clientWidth,'with room for it, the sentence is cut');
 const report=foot.querySelector('[data-box="reports"]');
 report.focus();
 report.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowDown',bubbles:true,cancelable:true}));
 const picked=foot.querySelector('[role="option"][aria-selected="true"]');
 check(picked===document.activeElement&&picked.querySelector('.rb.on')&&!picked.classList.contains('hd'),'the reporting picker does not focus its selected radio dot');
 picked.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true}));
 check(report.getAttribute('aria-expanded')==='false'&&document.activeElement===report,'Escape does not return focus to reporting');
}
"#);
}

/// **Note 4, the second screenshot: the first-frame decision.** *Render all —
/// 150 frames* crossed the question box's border where the entry's column is
/// narrow: the picture kept 40% of the box whatever the answers needed. The
/// picture gives way now, down to the inline card's own 52 pixels, before an
/// answer would. The inline card's buttons are checked at the same widths.
#[test]
fn mac_note_4_the_first_frame_answers_stay_inside_their_box() {
    draw("Mac-4-first-frame", (1100, 700), r#"
import './the-queue.js';
host.style.display='none';
const view=document.createElement('div');view.style.cssText='height:700px;display:flex;flex-direction:column';document.body.prepend(view);
screen('queue').itIsDrawn(view);
const said=(frames,asks)=>({theHeading:'Queue',lineCount:'1',line0Server:'s1',line0Name:'A6000',rowCount:'1',row0Job:'j1',row0Line:'0',row0Name:'tiles',row0State:'Needs your answer',row0StateIs:'ask',
 entryJob:'j1',entryName:'tiles',entryStatusCount:'1',entryStatus0Lead:'Needs your answer',
 ffJob:'j1',ffpreviewComing:'1',ffHeadingLead:'First-frame check · Frame 1',ff0SaidCount:'1',ff0Said0Lead:'Frame 1 downloaded.',
 ...(asks?{ffInTheQuestion:'1',heldCount:'1',held0SaidCount:'2',held0Said0Lead:'Frame 1 downloaded.',held0Said1Lead:'Render frames 1-'+frames+'?',
 held0FirstCount:'1',held0First0Lead:'Render all —',held0First0Value:frames,held0First0Trail:'frames',held0Answer:'Cancel job',held0AnswerAct:'cancel'}
 :{ffBlenderOutput:'Blender output',ffShowInQueue:'Show in Queue',ffShowInQueueJob:'j1'})});
for (const frames of ['150','12,000']) for (const asks of [true,false]) {
 tell('queue:the-queue',said(frames,asks));
 for (let width=560; width<=980; width+=30) {
  view.style.width=width+'px';
  const card=view.querySelector(asks?'.jwheld.ffask':'.ffunit');
  check(card,'no '+(asks?'question box':'check card')+' at '+width);
  if(!card) continue;
  for (const b of card.querySelectorAll('button')) {
   check(box(b).left>=box(card).left+1&&box(b).right<=box(card).right-1,'"'+b.textContent+'" runs from '+Math.round(box(b).left)+' to '+Math.round(box(b).right)+' in a box from '+Math.round(box(card).left)+' to '+Math.round(box(card).right)+' at '+width);
   check(b.getClientRects().length===1&&box(b).height<40,'"'+b.textContent+'" breaks at '+width);
  }
  const pic=card.querySelector('.ffpic');
  check(pic&&box(pic).width>=51,'the picture is '+(pic&&Math.round(box(pic).width))+' wide at '+width);
  // The whole picture, never a strip of it (2026-12-23), and beside the
  // question wherever the box has room for both.
  check(pic&&Math.abs(box(pic).height-box(pic).width)<=2,'the picture is '+(pic&&Math.round(box(pic).width))+' by '+(pic&&Math.round(box(pic).height))+' at '+width);
  const asked=card.querySelector('.ffq');
  if (asked&&box(card).width>=300) check(box(asked).left>=box(pic).right-1,'the question sits under the picture at '+width);
 }
}
"#);
}

/// **Note 4, the third screenshot: a folded Queue heading.** The running
/// job's name held a box six letters wide, so a short name such as *tiles*
/// stood apart from its bar; and where a long name made the heading wrap, the
/// bar and its percentage fell to the left under the name. The name now sits
/// against its bar, and the job, the bar and the percentage keep to the
/// heading's right end at 0%, 36% and 100%, long names too.
#[test]
fn mac_note_4_a_folded_queue_heading_keeps_its_job_beside_its_bar_at_the_right() {
    draw("Mac-4-queue-heading", (1200, 500), r#"
import './the-queue.js';
host.style.display='none';
const view=document.createElement('div');view.style.cssText='height:480px;display:flex;flex-direction:column';document.body.prepend(view);
screen('queue').itIsDrawn(view);
const line=(i,name,job,at)=>({['line'+i+'Server']:'s'+i,['line'+i+'Name']:name,['line'+i+'Badge']:'b1',['line'+i+'Rendering']:'1',['line'+i+'Waiting']:'0',['line'+i+'FoldedName']:job,['line'+i+'FoldedAt']:String(at),['line'+i+'FoldedCount']:'1',['line'+i+'Folded0Value']:at+'%'});
tell('queue:the-queue',{theHeading:'Queue',lineCount:'4',...line(0,'A6000','tiles',36),...line(1,'A6000','tiles',0),...line(2,'A6000','tiles',100),...line(3,'render-node-with-a-very-long-name-0042','kitchen_final_lighting_pass_v14',36),rowCount:'0',renderingWord:'rendering',waitingWord:'waiting'});
view.querySelectorAll('.qmach').forEach(h=>h.click());
for (let width=640; width<=1180; width+=60) {
 view.style.width=width+'px';
 const heads=[...view.querySelectorAll('.qmach')];
 const end=(h)=>box(h).right-parseFloat(getComputedStyle(h).paddingRight);
 const bars=heads.map(h=>box(h.querySelector('.qm2.shut .bar')).right);
 const percents=heads.map(h=>{const p=h.querySelector('.qm2.shut .mono');return box(p).right;});
 check(Math.max(...bars)-Math.min(...bars)<0.5,'at '+width+' the bars end at '+bars.map(Math.round).join(', '));
 heads.forEach((h,at)=>check(Math.abs(percents[at]-end(h))<1,'at '+width+' heading '+at+'\'s percentage ends '+Math.round(end(h)-percents[at])+' pixels short of the heading\'s end'));
 for (const h of heads.slice(0,3)) {
  const name=h.querySelector('.qmn'), r=document.createRange();r.selectNodeContents(name);
  const gap=box(h.querySelector('.qm2.shut .bar')).left-r.getBoundingClientRect().right;
  check(gap>=5&&gap<=7,'at '+width+' tiles stands '+Math.round(gap)+' pixels from its bar');
 }
 const long=heads[3], job=long.querySelector('.qmn'), itsBar=long.querySelector('.qm2.shut .bar');
 check(box(job).top<=box(itsBar).top,'at '+width+' the bar reads before the job it belongs to');
 if (box(job).bottom<=box(itsBar).top+1) check(box(job).right<=end(long)+0.5&&box(job).right>=end(long)-1,'at '+width+' the long job name, on a line of its own, ends '+Math.round(end(long)-box(job).right)+' pixels short of the heading\'s end');
 else check(box(job).right<=box(itsBar).left,'at '+width+' the long job name runs into its bar');
}
"#);
}

/// **Note 4, the fourth screenshot: Files' *New folder* row.** A second
/// attempt — Return again, or *Retry with admin access* — drew *Creating
/// folder…* under the last attempt's refusal, and the pressed control, its
/// label hidden for the turning mark, on a line of its own with the cross. A
/// row at work now says only that it is working; the refusal takes its place
/// again only if the new attempt is refused too.
#[test]
fn mac_note_4_a_new_folder_at_work_shows_no_old_refusal() {
    draw("Mac-4-new-folder", (900, 400), r#"
const rows=[{...row('akhsidbia'),icon:'folder',kind:'Folder',path:{shown:'/home/akhsidbia',bytes:[47,104,47,97]}}];
const answer={headers:{...headers,a_folder:'Folder'},folder:{shown:'/home',bytes:[47,104]},listing:{is:'rows',rows},toolbar:{rename:'Rename',around_an_act:{working:{'new-folder':'Creating folder…'},the_listing_saw_it:words('Name in use.')}}};
const refusal={said:words('Permission denied: can’t create a folder here.'),the_offer:'Retry with admin access',dismiss:'Dismiss',retry:{act:'new-folder',server:'made-up'}};
const seen=(e)=>e&&box(e).height>0;
for (const width of [520,700,900]) {
 host.style.width=width+'px';
 const edit={kind:'new-folder',path:null,was:'',typed:'12',refused:null,refusal};
 files.arrange(host,list,answer,edit); files.liveFolder([47,104]); files.theListIsDrawn(answer);
 await new Promise(r=>setTimeout(r,0));
 let answered; window.__TAURI__.core.invoke=()=>new Promise(r=>{answered=r;});
 const going=files.aFileActRuns('a_new_folder_is_made',{server:'made-up',folder:[47,104],name:[49,50],shown:[]},'new-folder',[]).then(files.theActIsAnsweredOn('made-up',edit));
 await new Promise(r=>setTimeout(r,0));
 let row=list.querySelector('.editing');
 const field=row.querySelector('input'), working=[...row.querySelectorAll('.fpending')].filter(seen);
 check(working.length===1&&working[0].textContent==='Creating folder…','at '+width+' the row at work says '+JSON.stringify(working.map(w=>w.textContent)));
 check(![...row.querySelectorAll('.deny, .fhint')].some(seen),'at '+width+' the last refusal stays beside Creating folder…');
 check(![...row.querySelectorAll('.spin')].some(seen),'at '+width+' a turning mark stands on the row');
 check(working[0]&&box(working[0]).top-box(field).bottom<8,'at '+width+' Creating folder… is not under the field');
 // **The refusal comes back only if the new attempt is refused too.**
 answered({is:'on-the-row',editing:{refused:null},refusal});
 await going; await new Promise(r=>setTimeout(r,0));
 row=list.querySelector('.editing');
 check(row&&![...row.querySelectorAll('.fpending')].some(seen),'at '+width+' Creating folder… stays after the refusal');
 const deny=row&&row.querySelector('.deny');
 check(seen(deny),'at '+width+' the refusal was not drawn again');
 const offer=deny&&deny.querySelector('button.mini');
 check(offer&&!offer.classList.contains('uway')&&box(offer).height>0,'at '+width+' Retry with admin access is still working');
 window.__TAURI__.core.invoke=()=>Promise.resolve(null);
}
"#);
}

/// **Note 4, the fifth screenshot, and note 6: a finished auto-download's
/// one-line card.** Its name read *tiles · end…* while the line saying where
/// it went had room to spare: that line took nearly all the shrinking, but
/// not all, and the name lost a fraction of a pixel and its last letters to
/// the ellipsis. The where-line now takes the spacer's room and gives all of
/// its own first; the name is cut only past half the line, or when the tag,
/// the count and the control leave it nothing.
#[test]
fn mac_note_4_a_finished_cards_name_reads_whole_while_the_line_has_room() {
    draw_keeping("Mac-4-finished-card", (1500, 400), &["transfers.js"], &format!("{A_TRANSFER}{}", r#"
import * as transfers from './transfers.js';
host.style.display='none';
const holder=document.createElement('div');holder.id='tscroll';document.body.prepend(holder);
const auto=(name)=>transfers.aRequest(aRequestOf('a1',{terminal:true,collapsed:true,tag_class:'auto',tag:'Auto-download',arrow:'↓',
 name:{pieces:[{said:''},{value:name},{said:'·'},{said:'ended'}]},count:words('5 / 5'),
 where_it_goes:{pieces:[{said:'From'},{value:'A6000'},{said:'·'},{said:'into'},{value:'/Users/artist/Desktop/Renders/tiles',is_path:true},{said:'·'},{said:'everything this job writes'},{said:'·'},{said:'ended —'},{value:'5'},{said:'of'},{value:'5'},{said:'files'}]},
 badge:'b1',control:{label:'Open the job',act:'open-the-job'},bar:null,files:[],job:'j1',job_link_label:'Open the job',
 job_blend_in_files:{label:'Tiles.blend',in_files:{folder:[1],name:[2],hover:'Show in Files'}}}));
const natural=(name)=>{const c=name.cloneNode(true);c.style.cssText='position:absolute;max-width:none;width:max-content;flex:none';name.parentNode.append(c);const w=box(c).width;c.remove();return w;};
for (const name of ['tiles','kitchen_final_lighting_pass_with_every_light_on_v14']) {
 holder.replaceChildren(auto(name));
 const card=holder.firstChild, header=card.querySelector('.rqh'), shown=header.querySelector('.rqn'), where=header.querySelector('.rqs'), control=header.querySelector('.mini');
 for (let width=620; width<=1480; width+=40) {
  holder.style.width=width+'px';
  const whole=natural(shown);
  const fits=whole<=box(header).width/2;
  if (fits) check(box(shown).width>=whole-0.001,'at '+width+' '+name+' is cut by '+(whole-box(shown).width).toFixed(3)+' pixels while the line beside it has '+Math.round(box(where).width)+' (screenshot 5)');
  else check(box(shown).width>=Math.min(whole,box(header).width/2)-0.5||box(where).width<0.5,'at '+width+' the long name gave way before the line beside it');
  check(box(shown).right<=box(where).left+0.5,'at '+width+' the name runs into the line beside it');
  check(box(control).right<=box(header).right+0.5&&control.getClientRects().length===1,'at '+width+' Open the job is pushed off the card');
 }
}
"#));
}

/// **Note 6: one *Finished* group, folded until the user opens it**, drawn by
/// the real `transfers.js`. A request that finishes moves into it by itself,
/// and the keyboard on it goes to the group's heading. Opened, the group stays
/// open across redraws and a change of filter, with the keyboard kept on its
/// heading; what still asks something stays out of it, in view.
#[test]
fn mac_note_6_finished_transfers_fold_into_one_group_the_user_opens() {
    draw_keeping("Mac-6-finished-group", (1180, 700), &["transfers.js"], &format!("{A_TRANSFER}{}", r#"
import * as transfers from './transfers.js';
host.style.display='none';
const view=document.createElement('div');view.style.cssText='width:1000px;height:660px;display:flex;flex-direction:column';document.body.prepend(view);
screen('transfers').itIsDrawn(view);
const base={heading:'Transfers',speeds:null,caps:words('No caps'),settings:'Settings',show:'Show',every_server:'All servers',servers:[],showing:'',foot:words('Closing Smoozy stops transfers.'),the_rails_figure:''};
const running=aRequestOf('r1');
const done=(id,more)=>aRequestOf(id,{terminal:true,collapsed:true,control:{label:'Show in Finder',act:'files-on-your-computer'},bar:null,files:[],in_the_finished_group:true,...more});
const amber=aRequestOf('amber',{terminal:true,collapsed:false,group_heading:'Needs attention · newest first',control:{label:'Open the job',act:'open-the-job'},bar:null,files:[],
 lines:[{tone:'amber',words:words('7 files already in this folder were not overwritten.'),link:null,due_at:null,trying_again_in:null,trying_again_now:null,seconds:null,cross:null}]});
const fold=()=>view.querySelector('#tscroll > details.reqfold');
const summary=()=>fold()&&fold().querySelector(':scope > summary');
const card=(id)=>view.querySelector('[data-request="'+id+'"]');
transfers.theScreenIsDrawn({...base,requests:[{...running,group_heading:'In progress · newest first'},done('d1')],finished_group:{heading:'Finished · newest first',how_many:'1'}});
check(fold()&&!fold().open,'the Finished group is not drawn folded');
check(fold()&&summary().textContent.includes('Finished · newest first')&&summary().querySelector('.k').textContent==='1','the group\'s heading reads '+JSON.stringify(summary()&&summary().textContent));
check(card('d1')&&card('d1').closest('.reqfold')&&!card('d1').checkVisibility(),'a finished request is in view outside the folded group');
check(view.querySelectorAll('#tscroll > h2.reqgroup').length===1,'the group carries a second heading');
// **The moment it finishes, it moves into the group, and the keyboard with it.**
card('r1').querySelector('button.mini').focus();
check(document.activeElement&&document.activeElement.textContent==='Stop','Stop did not take the focus');
transfers.theScreenIsDrawn({...base,requests:[done('d1'),done('r1')],finished_group:{heading:'Finished · newest first',how_many:'2'}});
check(card('r1').closest('.reqfold')&&!fold().open,'the request that finished is not in the folded group');
check(document.activeElement===summary(),'the keyboard went to '+(document.activeElement&&document.activeElement.tagName)+' when its request finished');
// **Opened, it stays open across redraws, a filter and new arrivals.**
summary().click();
check(fold().open,'the group did not open');
const s2={...base,requests:[{...amber},done('d1'),done('r1')],finished_group:{heading:'Finished · newest first',how_many:'2'}};
transfers.theScreenIsDrawn(s2);
check(fold().open,'a redraw folded the group the user opened');
check(document.activeElement===summary(),'a redraw took the keyboard off the group\'s heading');
check(card('d1').checkVisibility()&&card('r1').checkVisibility(),'the opened group shows nothing');
check(!card('amber').closest('.reqfold')&&box(card('amber')).bottom<=box(summary()).top,'what still asks something is not above the group, in view');
transfers.theScreenIsDrawn({...base,showing:'s2',requests:[done('d1')],finished_group:{heading:'Finished · newest first',how_many:'1'}});
check(fold().open&&summary().querySelector('.k').textContent==='1','the filter folded the group or kept the other server\'s count');
transfers.theScreenIsDrawn({...base,requests:[{...running,group_heading:'In progress · newest first'}],finished_group:null});
check(!fold(),'an empty Finished group is drawn');
transfers.theScreenIsDrawn(s2);
check(fold().open,'the group forgot it was opened while it was empty');
// **Folded again by the user, it stays folded.**
summary().click();
transfers.theScreenIsDrawn(s2);
check(!fold().open,'a redraw opened the group the user folded');
// **Its heading looks like the other groups' and shows the keyboard.**
const h2=view.querySelector('#tscroll > h2.reqgroup');
check(getComputedStyle(summary()).fontSize===getComputedStyle(h2).fontSize&&getComputedStyle(summary()).color===getComputedStyle(h2).color,'the group\'s heading is not the other headings\' face');
check(getComputedStyle(summary(),'::before').transform!=='none','the group\'s heading has no chevron');
check(getComputedStyle(summary()).listStyleType==='none'||getComputedStyle(summary()).display==='flex','the system\'s own marker stands beside the chevron');
"#));
}

/// **Want 1 of the product review, 2026-11-29: *Go to projects*.** Drawn by
/// `web/files.js` on the drawing's own stylesheet, light and dark, at the
/// opening size and the narrowest window. Outside `projects` it shows between
/// *1 selected* and Refresh, whole, inside the window, its real path on hover
/// opening inside the window; inside `projects` it is drawn and hidden, and
/// *1 selected* and Refresh do not move; while the line is down it greys and
/// takes no press. `Design/File Browser § Go to projects`.
#[test]
fn want_1_go_to_projects_keeps_its_room_at_every_size() {
    for (window, marks, name) in [((1280, 800), "", "Want-1-1280"), ((681, 560), "s1 s2 s3 s4", "Want-1-681")] {
        draw(name, window, &r#"
host.textContent='';
const shell=app('MARKS');shell.style.cssText='width:100%;height:100%;grid-template-rows:minmax(0,1fr)';
shell.innerHTML='<div class="body"><nav class="rail"><button class="item"><span class="lbl">All servers</span></button></nav><main class="main"><div class="files"><div class="flist"></div></div></main></div>';
const browser=shell.querySelector('.files'), rows=browser.querySelector('.flist'), toolbar=document.createElement('div');browser.prepend(toolbar);
const enc=(text)=>Array.from(new TextEncoder().encode(text));
const answer=(projects,unavailable)=>({toolbar:{upload:'Upload…',download:'Download',new_folder:'New folder',rename:'Rename',cut:'Cut',copy:'Copy',delete:'Delete',refresh:'Refresh',render_settings:'Render settings…',check_dependencies:'Check dependencies…',the_blend_pair:false,how_many_chosen:words('1','selected'),go_to_projects:'Go to projects',projects},unavailable,listing:{is:'rows',rows:[]}});
const outside=answer({shown:'/ephemeral/projects',bytes:enc('/ephemeral/projects')},[]);
files.arrange(browser,rows,outside,null);files.roughTools(toolbar);files.theToolbarIsDrawn(outside);
const slot=()=>toolbar.querySelector('.goslot'), go=()=>slot().querySelector('button'), note=()=>toolbar.querySelector('.selnote'), refresh=()=>toolbar.lastElementChild;
const last=[...toolbar.children].slice(-3).map(one=>one.className);
check(last.join('|')==='selslot|goslot|ib','the last three read '+last.join('|'));
check(getComputedStyle(go()).visibility==='visible','outside projects it does not show');
check(go().textContent.replace(/ /g,' ')==='Go to projects','it reads '+go().textContent);
check(box(go()).width>0&&go().scrollWidth<=go().clientWidth+1,'its word is cut');
check(box(go()).left>=box(browser).left&&box(go()).right<=box(browser).right+1&&box(go()).right<=innerWidth,'it leaves the toolbar: '+JSON.stringify(box(go()))+' in '+JSON.stringify(box(browser)));
check(box(note()).right<=box(go()).left+0.5||box(go()).right<=box(note()).left+0.5||box(note()).top>=box(go()).bottom-0.5||box(go()).top>=box(note()).bottom-0.5,'it sits on 1 selected');
check(box(go()).right<=box(refresh()).left+0.5||box(refresh()).top>=box(go()).bottom-0.5,'it sits on Refresh');
const ink=getComputedStyle(go()).color, ground=getComputedStyle(go()).backgroundColor;
check(ink!==ground,'its word is drawn in its own ground: '+ink);
go().dispatchEvent(new Event('mouseenter'));
const tip=browser.querySelector('.fsztip');
check(tip&&tip.textContent==='/ephemeral/projects','its hover reads '+(tip&&tip.textContent));
if(tip){check(box(tip).left>=0&&box(tip).right<=innerWidth+0.5&&box(tip).bottom<=innerHeight+0.5,'its hover leaves the window: '+JSON.stringify(box(tip)));}
go().dispatchEvent(new Event('mouseleave'));
const before={slot:box(slot()),note:box(note()),refresh:box(refresh())};
const inside=answer(null,[]);
files.arrange(browser,rows,inside,null);files.theToolbarIsDrawn(inside);
check(getComputedStyle(go()).visibility==='hidden','inside projects it still shows');
const after={slot:box(slot()),note:box(note()),refresh:box(refresh())};
for(const one of ['slot','note','refresh']) check(Math.abs(after[one].left-before[one].left)<0.5&&Math.abs(after[one].top-before[one].top)<0.5&&Math.abs(after[one].width-before[one].width)<0.5,one+' moved when the button went: '+JSON.stringify(before[one])+' to '+JSON.stringify(after[one]));
const down=answer({shown:'/ephemeral/projects',bytes:enc('/ephemeral/projects')},['upload','download']);
files.arrange(browser,rows,down,null);files.theToolbarIsDrawn(down);
check(browser.classList.contains('offline'),'the line down is not marked');
check(getComputedStyle(go()).visibility==='visible'&&Number(getComputedStyle(go()).opacity)<0.6&&getComputedStyle(go()).pointerEvents==='none','while the line is down it does not grey: '+getComputedStyle(go()).opacity);
// The list last read: every control off, and a folder read before takes a press.
const kept={...down,still_open:[enc('/etc/ssl')]};
files.theToolbarIsDrawn(kept);
check([...toolbar.querySelectorAll('button')].every(one=>one.disabled),'a control over the list last read can be pressed');
check(Number(getComputedStyle(refresh()).opacity)>0.15,'a control off is lost to the eye: '+getComputedStyle(refresh()).opacity);
rows.innerHTML='<button class="frow held"><span></span><span class="fname">ssl</span></button><button class="frow"><span></span><span class="fname">ssh</span></button>';
const [heldRow,otherRow]=rows.children;
check(getComputedStyle(heldRow).pointerEvents==='auto'&&getComputedStyle(otherRow).pointerEvents==='none','the rows that open are not the ones that take a press');
"#.replace("MARKS", marks));
    }
}

/// **Want 10 of the product review, 2026-11-29: the two filters at every
/// size** — `Design/File Browser § Filtering the folder` and `Design/Queue &
/// History § Filtering History`. Files' box is drawn by the page itself into
/// the bottom bar: just before *Show hidden files*, on the bar's one line,
/// inside the bar and the window, overlapping nothing, and **neither the box
/// nor the checkbox moves** when something is typed or the count changes
/// width. History's line sits under the heading, its box the list's width
/// less the gutters, at the list's narrowest and widest. At 1280×800 and at
/// the narrowest window, 681×560, light and dark.
#[test]
fn want_10_the_filters_fit_at_every_size() {
    for (window, marks, name) in [((1280, 800), "", "Want-10-1280"), ((681, 560), "s1 s2 s3 s4", "Want-10-681")] {
        draw(name, window, &r#"
host.textContent='';
const shell=app('MARKS');shell.style.cssText='width:100%;height:100%;grid-template-rows:minmax(0,1fr)';
shell.innerHTML='<div class="body"><nav class="rail"><button class="item"><span class="lbl">All servers</span></button></nav><main class="main"><div class="files"></div></main></div>';
const browser=shell.querySelector('.files');
(window.__tabs||[])[0].itIsDrawn(browser);
files.roughServer('made-up');
const answer=(count)=>({folder:{shown:'/home/ubuntu/kitchen',bytes:[]},listing:{is:'rows',rows:[]},bottom:{uploads_go_to:{pieces:[{said:'Uploads go to'},{value:'kitchen/'}]},uploads_go_to_whole:'/home/ubuntu/kitchen',what_is_in_the_folder:words(count,'folders'),show_hidden_files:{label:'Show hidden files',ticked:false},free_space:{pieces:[{value:'61 GB'},{said:'free in this folder'}]},filter:'Filter this folder'}});
files.theBottomBarIsDrawn(answer('4 files, 2'));
const bar=browser.querySelector('.fbar'), filter=bar.querySelector('input.ffilter'), tick=bar.querySelector('label.fhid');
check(filter&&tick,'the bar has no filter or no checkbox');
const kids=[...bar.children];
check(kids.indexOf(filter)===kids.indexOf(tick)-1&&kids[kids.length-1]===tick,'the filter is not just before Show hidden files at the bar\'s end');
check(filter.placeholder==='Filter this folder','its word reads '+filter.placeholder);
const inside=(one,within)=>box(one).left>=box(within).left-0.5&&box(one).right<=box(within).right+0.5&&box(one).top>=box(within).top-0.5&&box(one).bottom<=box(within).bottom+0.5;
check(inside(filter,bar)&&box(filter).right<=innerWidth,'the filter leaves the bar: '+JSON.stringify(box(filter))+' in '+JSON.stringify(box(bar)));
check(inside(tick,bar)&&box(tick).right<=innerWidth,'the checkbox leaves the bar');
check(Math.abs(box(filter).width-130)<1,'the filter is '+box(filter).width+' wide');
const probe=document.createElement('span');probe.textContent='Filter this folder';probe.style.whiteSpace='nowrap';bar.append(probe);check(box(probe).width+18<=box(filter).width,'its word is cut: '+box(probe).width+' in '+box(filter).width);probe.remove();
const pieces=kids.filter(one=>one!==filter&&!one.classList.contains('grow')&&box(one).width>0);
for(let a=0;a<pieces.length;a+=1){const one=box(pieces[a]);check(one.right<=box(filter).left+0.5||one.left>=box(filter).right-0.5,'the filter sits on '+pieces[a].textContent);}
check(box(bar).height<46,'the bar takes two lines: '+box(bar).height);
check(Math.abs((box(filter).top+box(filter).bottom)/2-(box(tick).top+box(tick).bottom)/2)<3,'the filter and the checkbox are not on one line');
const before={filter:box(filter),tick:box(tick)};
filter.value='kitchen';
files.theBottomBarIsDrawn(answer('5,001 files, 1,200'));
check(bar.querySelector('input.ffilter')===filter&&filter.value==='kitchen','a redraw took the filter or its typing');
for(const [one,el] of [['filter',filter],['tick',bar.querySelector('label.fhid')]]){const now=box(el);check(Math.abs(now.left-before[one].left)<0.5&&Math.abs(now.top-before[one].top)<0.5,one+' moved: '+JSON.stringify(before[one])+' to '+JSON.stringify(now));}
check(getComputedStyle(filter).fontSize===getComputedStyle(bar).fontSize,'the filter is not in the bar\'s size: '+getComputedStyle(filter).fontSize);
// History's line, at the list's narrowest and widest.
for(const width of [280,620]){
  const list=document.createElement('div');list.className='qlist';list.style.cssText='position:absolute;left:0;top:0;height:300px;width:'+width+'px';document.body.append(list);
  list.innerHTML='<div class="qhead"><h1>History</h1><span class="grow"></span><span class="qsub">128 jobs · kept until you clear them</span><span class="hclear"><button type="button" class="mini">Clear this server’s history</button><button type="button" class="mini danger">Clear all history</button></span></div><div class="hfilter"><input class="fld" type="text" placeholder="Filter"></div><div class="qscroll"><button type="button" class="hrow"><span class="hn">Kitchen</span></button></div>';
  const head=list.querySelector('.qhead'), line=list.querySelector('.hfilter'), field=line.querySelector('input'), rows=list.querySelector('.qscroll');
  check(box(line).top>=box(head).bottom-0.5&&box(rows).top>=box(line).bottom-0.5,'History\'s filter is not between the heading and the rows at '+width);
  check(inside(field,line)&&box(field).width>width-60&&box(field).right<=width+0.5,'History\'s filter is '+box(field).width+' wide in a '+width+' list');
  check(getComputedStyle(field).fontFamily===getComputedStyle(head).fontFamily,'History\'s filter is not in the page\'s face');
  list.remove();
}
"#.replace("MARKS", marks));
    }
}

/// **Want 3 of the product review, 2026-11-29: two servers' questions are
/// asked one at a time, and Edit carries *Connect on launch*.** Two servers
/// connecting at launch can each need the passphrase box, or each meet a
/// changed host key, at once. The real `keys.js` and `servers.js`: the first
/// ask stays on screen and the second waits, never over it; answering or
/// cancelling the first opens the second, each answer reaching its own
/// server; *Accept and connect* closes its box; nothing stays open after.
/// Edit draws the tick box under its fields, ticked as the server's switch
/// stands, and *Save* sends it as the box shows it. Fails before (the old
/// pages, through `SMOOZY_UI_SIZE_WEB`): the second ask replaced the first,
/// and Edit had no tick box.
#[test]
fn want_3_two_servers_questions_are_asked_one_at_a_time() {
    draw("Want-3-questions", (1000, 700), r#"
import * as servers from './servers.js';
host.style.display='none';
const main=document.createElement('main');main.className='main';main.style.cssText='position:fixed;inset:0';document.body.prepend(main);
const asked=[];window.__TAURI__.core.invoke=(c,a)=>{asked.push([c,a||{}]);return Promise.resolve(null);};
const open=()=>[...document.querySelectorAll('.modal')].filter(m=>!m.closest('[hidden]')&&box(m).height>0);
// ── The passphrase box, two asks at once ──
const ask=(server,name)=>({passphraseFor:'Passphrase for',theKeyNamed:'id_ed25519',connectingTo:'Connecting to',theServerNamed:name,thePassphraseField:'Passphrase',cancel:'Cancel',connect:'Connect',server,row:'k1'});
tell('keys:the-passphrase-ask',ask('s1','Night box'));
tell('keys:the-passphrase-ask',ask('s2','Day box'));
const named=()=>{const m=open()[0];return m?m.querySelector('.msub b').textContent:null;};
const button=(words)=>open().length?[...open()[0].querySelectorAll('button')].find(b=>b.textContent===words):null;
check(open().length===1,'the asks stacked: '+open().length+' boxes');
check(named()==='Night box','the second ask replaced the first: '+named());
button('Cancel').click();
check(asked.some(([c,a])=>c==='the_passphrase_box_was_cancelled'&&a.server==='s1'),'the first cancel did not reach its server');
check(open().length===1&&named()==='Day box','the second ask did not open after the first: '+named());
open()[0].querySelector('input').value='typed';
button('Connect').click();
check(asked.some(([c,a])=>c==='the_passphrase_box_was_answered'&&a.server==='s2'),'the second answer did not reach its server');
check(open().length===0,'a passphrase box stayed after both');
// ── Edit's tick box ──
const said={heading:{pieces:[{said:'Edit'},{value:'Night box'}]},host:'Host',host_placeholder:'Host, or paste the SSH command',port:'Port',username:'Username',key:'Key',name:'Name',new_key:'New key…',cancel:'Cancel',save:'Save',the_host:'203.0.113.7',the_port:'22',the_username:'root',the_name:'Night box',the_key_identifier:'k1',the_key_shows_as:'id_ed25519',choose_a_key:'Choose a key',the_standard_port:'22',the_username_note:'Changing the username clears this server’s saved password.',forget_it:'Clear',fallback_folder:'Fallback folder',the_fallback_folder:'',the_fallback_placeholder:'Smoozy’s folder',the_fallback_note:'Where jobs go when their output folder can’t be used here.',fallback_picker:{can_browse:false,choose:'Choose…',title:'Choose fallback folder',unavailable:'Connect to browse folders.',changed:'Save connection changes to browse folders.',up:'Up one folder',use_this_folder:'Use this folder',loading:'Loading folders…',empty:'No folders.',failure:'Could not list folders.',unselectable:'x'},connect_on_launch:'Connect on launch',it_connects_on_launch:true};
servers.theEditDialogIsDrawn('s1',said);
const edit=open()[0];
const closeTheEdit=()=>{const cancel=edit&&[...edit.querySelectorAll('button')].find(b=>b.textContent==='Cancel');if(cancel)cancel.click();};
const ticks=edit?[...edit.querySelectorAll('.togs2 .box')]:[];
check(ticks.length===1&&ticks[0].textContent.endsWith('Connect on launch'),'Edit has no Connect on launch: '+ticks.map(t=>t.textContent).join('|'));
if(ticks.length===1){
  const tick=ticks[0], fields=edit.querySelector('.frm');
  check(tick.classList.contains('on')&&tick.getAttribute('aria-checked')==='true','the tick box does not start as the switch stands');
  check(box(tick).top>=box(fields).bottom-0.5&&box(tick).right<=box(edit.querySelector('.mbox')).right+0.5,'the tick box is not under the fields, inside the box');
  tick.click();
  asked.length=0;
  button('Save').click();
  const saved=asked.find(([c])=>c==='an_edit_is_saved');
  check(saved&&saved[1].connectAtLaunch===false,'Save did not send the switch as the box shows it: '+JSON.stringify(saved));
}
closeTheEdit();
check(open().length===0,'Edit stayed open after Cancel');
// ── The changed host key, two at once ──
const identity={heading:{lead:'',values:[],rest:'— host key changed',the_rest_joins:false},said:'This address now has a different host key.',accepting:'Accepting trusts the server without verifying it.',do_not_connect:'Do not connect',accept:'Accept and connect'};
servers.theChangedIdentityIsAsked('s1',identity,'Night box');
servers.theChangedIdentityIsAsked('s2',identity,'Day box');
const heading=()=>open().length?open()[0].querySelector('h3').textContent:'';
check(open().length===1&&heading().startsWith('Night box'),'the second host key replaced the first: '+heading());
button('Do not connect').click();
check(open().length===1&&heading().startsWith('Day box'),'the second host key did not open after the first: '+heading());
asked.length=0;
button('Accept and connect').click();
check(asked.some(([c,a])=>c==='an_act_that_needs_a_connection'&&a.act==='accept-the-identity'&&a.server==='s2'),'the accept did not reach its server');
check(open().length===0,'the box stayed open after Accept and connect');
"#);
}

/// **W3's small fix beside want 3, 2026-11-29: in Files' bottom bar the count
/// and the free space are one line with a dot between them and a space on
/// either side**, as every dotted line is drawn. The drawing read *3 files, 0
/// folders ·61 GB free in this folder* — the space on the wrong side of the
/// dot — and the page drew no dot at all. The real `files.js`: the line reads
/// *4 files, 2 folders · 61 GB free in this folder*, the free space keeps its
/// path on hover, and a bar with no free space reading draws the count
/// alone, with no dot. The drawing holds no dot with its space on one side.
#[test]
fn w3_the_count_and_the_free_space_have_a_dot_with_a_space_on_either_side() {
    let drawing = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Preparation/Design/Mockup/Smoozy.html"))
        .expect("the drawing");
    for wrong in ["folders ·<b", "folders &#183;<b", "\\u00b7<b"] {
        assert!(!drawing.contains(wrong), "the drawing still has {wrong:?}");
    }
    assert!(drawing.contains("5&#160;files, 3&#160;folders &#183; <b"), "the drawing's line is not spaced on both sides");
    draw("W3-dot", (1280, 800), r#"
host.textContent='';
const shell=app('');shell.style.cssText='width:100%;height:100%;grid-template-rows:minmax(0,1fr)';
shell.innerHTML='<div class="body"><nav class="rail"><button class="item"><span class="lbl">All servers</span></button></nav><main class="main"><div class="files"></div></main></div>';
const browser=shell.querySelector('.files');
(window.__tabs||[])[0].itIsDrawn(browser);
files.roughServer('made-up');
const answer=(free)=>({folder:{shown:'/home/ubuntu/kitchen',bytes:[]},listing:{is:'rows',rows:[]},bottom:{uploads_go_to:{pieces:[{said:'Uploads go to'},{value:'kitchen/'}]},uploads_go_to_whole:'/home/ubuntu/kitchen',what_is_in_the_folder:words('4 files, 2','folders'),show_hidden_files:{label:'Show hidden files',ticked:false},free_space:free,filter:'Filter this folder'}});
files.theBottomBarIsDrawn(answer({pieces:[{value:'61 GB'},{said:'free in this folder'}]}));
const bar=browser.querySelector('.fbar');
const plain=(t)=>t.replace(/ /g,' ');
const pieces=[...bar.children].filter(one=>one.tagName==='SPAN'&&!one.classList.contains('grow'));
const line=pieces.find(one=>plain(one.textContent).includes('free in this folder'));
check(line&&plain(line.textContent)==='4 files, 2 folders · 61 GB free in this folder','the line reads '+JSON.stringify(line&&line.textContent));
check(line&&[...line.querySelectorAll('span')].some(one=>one.title==='/home/ubuntu/kitchen'&&plain(one.textContent).startsWith('61 GB')),'the free space lost its path on hover');
check(box(bar).height<46,'the bar takes two lines: '+box(bar).height);
files.theBottomBarIsDrawn(answer(undefined));
const alone=[...bar.children].filter(one=>one.tagName==='SPAN'&&!one.classList.contains('grow')).map(one=>plain(one.textContent));
check(alone.includes('4 files, 2 folders')&&!alone.some(t=>t.includes('·')),'with no free space the count reads '+JSON.stringify(alone));
"#);
}

/// **Wants 7 and 8 of the product review, 2026-11-30: the *may not fit*
/// pre-flight warning boxes fit cleanly at every size, light and dark** —
/// Files' upload space box (`fb-space`), Transfers' standalone and joined
/// manual-download space boxes (`dl-space`), and Dependency Check's standalone
/// (`chk-space`) and joined (`#ckover`) space warnings.
#[test]
fn wants_7_and_8_the_may_not_fit_boxes_fit_at_every_size() {
    for (window, name) in [((1280, 800), "Want-7-8-1280"), ((681, 560), "Want-7-8-681")] {
        draw_keeping(name, window, &["transfers.js", "the-dependency-check.js"], r#"
import * as transfers from './transfers.js';
import * as depcheck from './the-dependency-check.js';
const lines=(el)=>{const r=document.createRange();r.selectNodeContents(el);return new Set([...r.getClientRects()].filter(x=>x.width>0).map(x=>Math.round(x.top))).size;};
const verifyModal=(modal, label)=>{
  const mbox=modal.querySelector('.mbox'), h3=mbox.querySelector('h3'), btns=[...mbox.querySelectorAll('.mrow button')];
  check(box(mbox).left>=0&&box(mbox).right<=innerWidth&&box(mbox).top>=0&&box(mbox).bottom<=innerHeight, label+': mbox leaves window');
  check(!mbox.textContent.includes('will not fit'), label+': says will not fit');
  check(h3&&lines(h3)===1, label+': heading wraps');
  check(btns.length===2&&lines(btns[0])===1&&lines(btns[1])===1&&btns[0].scrollWidth<=btns[0].clientWidth+1&&btns[1].scrollWidth<=btns[1].clientWidth+1, label+': buttons wrap or clip');
  check(box(btns[0]).right<=box(btns[1]).left+0.5, label+': buttons overlap');
};
const upSizes={pieces:[{value:'12\u00a0GB'},{said:'to upload ·'},{value:'5.0\u00a0GB'},{said:'free.'}]};
const dlSizes={pieces:[{value:'12\u00a0GB'},{said:'to download ·'},{value:'5.0\u00a0GB'},{said:'free.'}]};

// 1. Files upload space box (`fb-space`).
(window.__tabs||[])[0].itIsDrawn(host);
const fb=files.theUploadSpaceBox({headline:'This upload may not fit',sizes:upSizes,cancel:'Cancel',upload_anyway:'Upload\u00a0anyway'},'req-u1');
verifyModal(document.querySelector('.modal'),'fb-space');
fb.close();

// 2. Transfers standalone & joined download space box (`dl-space`).
transfers.theDownloadAnswered({what:'ItAsks',request:'req-d1',headline:words('This download may not fit'),sizes:dlSizes,cannot_vouch_for:null,refusals:null,answers:[{label:'Cancel',act:'stop'},{label:'Download\u00a0anyway',act:'download-anyway'}]});
let dlModal=document.querySelector('.modal');
verifyModal(dlModal,'dl-space');
dlModal.querySelector('.mrow button').click();

transfers.theDownloadAnswered({what:'ItAsks',request:'req-d2',headline:words('This download may not fit'),sizes:dlSizes,cannot_vouch_for:words('2 files may be incomplete.'),refusals:words('1 folder could not be read on the server.'),answers:[{label:'Cancel',act:'stop'},{label:'Download\u00a0anyway',act:'download-anyway'}]});
dlModal=document.querySelector('.modal');
verifyModal(dlModal,'dl-space-joined');
check(dlModal.querySelectorAll('.mwarn').length===2,'dl-space-joined missing mwarn lines');
dlModal.querySelector('.mrow button').click();

// 2b. Files already on this computer: the upload's box, with a long folder and
// names (Files, downloads and transfers, row 4, 2026-12-23).
transfers.theDownloadAnswered({what:'ItAsks',request:'req-d3',headline:{pieces:[{value:'40'},{said:'of these'},{value:'300'},{said:'files are already in'},{value:'/Users/artist/Renders/client work/kitchen — final v4 with the long name'}]},compared_by:'Matched by name; contents not compared.',names:['beauty/0001.exr','beauty/a very long file name which goes on and on past the width of any box there is/0002.exr','mist/0001.exr','mist/0002.exr','previews/0001.jpg'],and_more:words('35 more'),cannot_vouch_for:words('2 files may be incomplete.'),refusals:null,answers:[['Replace','replace'],['Keep both','keep-both'],['Skip existing','skip-existing'],['Stop','stop']].map(([label,act])=>({label,act}))});
dlModal=document.querySelector('.modal');
{const mbox=dlModal.querySelector('.mbox'), list=dlModal.querySelector('.clist'), btns=[...dlModal.querySelectorAll('.mrow button')];
check(box(mbox).left>=0&&box(mbox).right<=innerWidth&&box(mbox).top>=0&&box(mbox).bottom<=innerHeight,'dl-exists leaves the window');
check(list&&list.children.length===6&&list.scrollWidth<=list.clientWidth+1,'dl-exists: the names are cut across or missing');
check(mbox.querySelector('h3').scrollWidth<=mbox.querySelector('h3').clientWidth+1,'dl-exists: the heading is cut');
check(btns.length===4&&btns.every(one=>lines(one)===1&&one.scrollWidth<=one.clientWidth+1),'dl-exists: buttons wrap or clip');}
dlModal.querySelector('.mrow button').click();

// 3. Dependency check standalone (`chk-space`) & joined (`#ckover`).
const sheet=document.createElement('div');sheet.style.cssText='position:fixed;inset:0';document.body.append(sheet);
const body=document.createElement('div');sheet.append(body);
const held={body,boxes:[],answer:null};
depcheck.theMayNotFitIsDrawn('srv',{the_may_not_fit:{headline:'This upload may not fit',sizes:upSizes,cancel:'Cancel',upload_anyway:'Upload\u00a0anyway'}},held);
verifyModal(sheet.querySelector('[data-box="may-not-fit"]'),'chk-space');
sheet.querySelector('[data-box="may-not-fit"]').remove();held.boxes=[];

depcheck.theOverwriteIsDrawn('srv',{the_overwrite:{title:'Replace 1 file on the server?',what_was_read:['Another file is already at this path on the server.'],location:'/ephemeral/smoozy/assets/files/Users/alex/tex/oak.exr',live_jobs:null,the_folder:null,may_not_fit:{sentence:'This upload may not fit.',sizes:upSizes},stop:'Stop',replace:'Replace'}},held);
const overModal=sheet.querySelector('[data-box="overwrite"]');
verifyModal(overModal,'chk-over-joined');
check(overModal.querySelectorAll('.mwarn').length===1,'chk-over-joined missing mwarn');
sheet.remove();
"#);
    }
}

/// **Want 6 of the product review, 2026-11-30: the quit-confirmation box fits
/// cleanly at every size (1280×800, 900×600, 681×560), light and dark**,
/// focuses *Cancel* initially, answers `quit: false` on *Cancel* or Escape,
/// answers `quit: true` on *Quit*, wraps Tab between its two buttons, and
/// replaces rather than stacks if opened a second time.
#[test]
fn want_6_quit_box_fits_at_every_size() {
    for (window, name) in [
        ((1280, 800), "Want-6-1280"),
        ((900, 600), "Want-6-900"),
        ((681, 560), "Want-6-681"),
    ] {
        draw_keeping(name, window, &["menus.js"], r#"
import './menus.js';
const asked=[];
const prevInvoke=window.__TAURI__.core.invoke;
window.__TAURI__.core.invoke=(command,args)=>{asked.push([command,args]);return prevInvoke?prevInvoke(command,args):Promise.resolve(null);};
const tell=(kind,said)=>{for(const fn of (window.__told||{})[kind]||[]) fn({kind,said});};
const both={
  heading:'Quit\u00a0Smoozy?',
  transfersStop:'Uploads and downloads in progress\u00a0stop.',
  setupsStop:'Server setups in progress\u00a0stop.',
  jobsKeepRendering:'Jobs keep rendering on their\u00a0servers.',
  cancel:'Cancel',
  quit:'Quit',
};
const verifyFit=(label)=>{
  const modals=[...document.querySelectorAll('.quit-box')];
  check(modals.length===1, label+': expected 1 quit box, got '+modals.length);
  const mbox=modals[0].querySelector('.mbox');
  const r=box(mbox);
  check(r.left>=0&&r.right<=innerWidth&&r.top>=0&&r.bottom<=innerHeight, label+': quit box leaves window');
  check(mbox.scrollWidth<=mbox.clientWidth+1, label+': quit box overflows horizontally');
  const btns=[...mbox.querySelectorAll('.mact button')];
  check(btns.length===2&&btns[0].textContent==='Cancel'&&btns[1].textContent==='Quit', label+': unexpected buttons');
  check(box(btns[0]).right<=box(btns[1]).left+0.5, label+': buttons overlap');
  check(document.activeElement===btns[0], label+': Cancel must have initial focus');
};

// 1. Transfers + setups: open, verify fit, open again (no stacking), Escape -> Cancel.
tell('menus:quit-box', both);
tell('menus:quit-box', both);
verifyFit('both');
const mbox=document.querySelector('.quit-box .mbox');
const text=mbox.querySelector('.msub').textContent.replace(/\u00a0/g,' ');
check(text.includes('Uploads and downloads in progress stop.')&&text.includes('Server setups in progress stop.')&&text.includes('Jobs keep rendering on their servers.'), 'missing sentences: '+text);

// Tab wraps Cancel -> Quit -> Cancel.
document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true,cancelable:true}));
check(document.activeElement&&document.activeElement.textContent==='Quit','Tab did not move to Quit');
document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true,cancelable:true}));
check(document.activeElement&&document.activeElement.textContent==='Cancel','Tab did not wrap back to Cancel');

// Escape cancels without quitting.
asked.length=0;
document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true}));
check(document.querySelectorAll('.quit-box').length===0,'Escape did not close quit box');
check(asked.some(([c,a])=>c==='the_quit_box_is_answered'&&a&&a.quit===false),'Escape did not send quit:false: '+JSON.stringify(asked));

// 2. Transfers only: click Cancel.
tell('menus:quit-box', {heading:both.heading,transfersStop:both.transfersStop,jobsKeepRendering:both.jobsKeepRendering,cancel:both.cancel,quit:both.quit});
verifyFit('transfers-only');
asked.length=0;
document.querySelector('.quit-box .mact button.quiet').click();
check(document.querySelectorAll('.quit-box').length===0,'Cancel did not close quit box');
check(asked.some(([c,a])=>c==='the_quit_box_is_answered'&&a&&a.quit===false),'Cancel did not send quit:false');

// 3. Setups only: click Quit.
tell('menus:quit-box', {heading:both.heading,setupsStop:both.setupsStop,jobsKeepRendering:both.jobsKeepRendering,cancel:both.cancel,quit:both.quit});
verifyFit('setups-only');
asked.length=0;
document.querySelectorAll('.quit-box .mact button')[1].click();
check(document.querySelectorAll('.quit-box').length===0,'Quit did not close quit box');
check(asked.some(([c,a])=>c==='the_quit_box_is_answered'&&a&&a.quit===true),'Quit did not send quit:true');
"#);
    }
}

/// **Want 9 of the product review (revised 2026-11-30): the Queue heading's
/// Pause / Play icon button (`.qpause`), inline *Paused* label (`.qpaused`),
/// tooltips fit cleanly at
/// narrow and wide sizes, light and dark**, keep *Paused* and the button
/// visible when folded, omit the button when disconnected/stale, and fit the
/// rail pause icon beside the status dot in both wide and collapsed (`s4`)
/// rails.
#[test]
fn want_9_the_pause_button_and_rail_indicator_fit_at_every_size() {
    for (window, name) in [((1280, 800), "Want-9-1280"), ((681, 560), "Want-9-681")] {
        draw(name, window, r#"
import './the-queue.js';
host.style.display='none';
const view=document.createElement('div');
view.style.cssText='width:100%;height:100%;display:flex;flex-direction:column';
document.body.prepend(view);
const asked=[];
window.__TAURI__.core.invoke=(command,args)=>{
  asked.push([command,args]);
  return Promise.resolve(command==='the_pane_layout'?{seams:[]}:null);
};
screen('queue').itIsDrawn(view);
const lines=(el)=>{const r=document.createRange();r.selectNodeContents(el);return new Set([...r.getClientRects()].filter(x=>x.width>0).map(x=>Math.round(x.top))).size;};
tell('queue:the-queue',{
  theHeading:'Queue',
  lineCount:'4',
  line0Server:'s1', line0Name:'RunPod 4090', line0Badge:'b1', line0Rendering:'1', line0Waiting:'1', line0PauseOffered:'yes',
  line1Server:'s2', line1Name:'Vast 5060', line1Badge:'b2', line1Rendering:'1', line1Waiting:'2', line1PauseOffered:'yes', line1Paused:'yes',
  line2Server:'s3', line2Name:'Overnight box', line2Badge:'b4', line2PauseOffered:'yes', line2Paused:'yes',
  line3Server:'s4', line3Name:'Offline box', line3Badge:'b3', line3LastSeen:'1762900000', line3Paused:'yes',
  rowCount:'2',
  row0Job:'j1', row0Line:'0', row0Name:'Shot_010', row0Grip:'yes',
  row1Job:'j2', row1Line:'1', row1Name:'Shot_020', row1Grip:'yes',
  entryJob:'j1',
  renderingWord:'rendering', waitingWord:'waiting', notUpdatingWord:'Not updating', lastSeenWord:'last seen',
  whatDraggingDoes:'Drag a row to reorder its server’s queue, or a group’s heading to move the group.',
  andTheRowsOwnMenu:'Right-click a row for', moveToTheTop:'Move to the top of the queue',
  pauseQueueTip:'Finish the current job and hold upcoming jobs',
  resumeQueueWord:'Resume queue',
  pausedWord:'Paused',
});
const qlist=view.querySelector('.qlist');
const sections=[...view.querySelectorAll('section.qmgroup')];
check(sections.length===4,'expected 4 server sections, got '+sections.length);
check(!view.querySelector('.qgh[data-paused]'),'old paused strip must not exist');

const verifyHeading=(section, expectPaused, expectBtn, label)=>{
  const wrap=section.querySelector('.qmach-wrap');
  const head=section.querySelector('button.qmach');
  const btn=section.querySelector('button.qpause');
  const lr=box(qlist), wr=box(wrap), hr=box(head);
  check(wr.left>=lr.left-1 && wr.right<=lr.right+1, label+': heading wrap overflows list');
  check(wrap.scrollWidth<=wrap.clientWidth+1, label+': heading wrap scrollWidth exceeds clientWidth');
  const tag=head.querySelector('.qm2.open .qpaused');
  if(expectPaused){
    check(tag && tag.textContent==='Paused', label+': missing inline Paused');
    if(tag) check(lines(tag)===1, label+': Paused wrapped');
  } else {
    check(!tag, label+': unexpected Paused label on running server');
  }
  if(expectBtn){
    check(btn, label+': missing pause/play button');
    if(btn){
      const br=box(btn);
      check(br.width>=24 && br.height>=22, label+': button too small');
      check(br.left>=hr.right-1, label+': button overlaps heading');
      check(br.right<=lr.right-4, label+': button too close to right edge');
      const wantTip=expectPaused?'Resume queue':'Finish the current job and hold upcoming jobs';
      check(btn.getAttribute('aria-label')===wantTip, label+': wrong aria-label: '+btn.getAttribute('aria-label'));
      const tip=btn.querySelector('.ibl');
      check(tip && tip.textContent===wantTip, label+': wrong tooltip text');
      check(btn.classList.contains('paused')===expectPaused, label+': wrong paused class');
      // Tooltip stays inside the list on the right and left.
      if(tip){
        const tr=box(tip);
        check(tr.right<=lr.right+1, label+': tooltip overflows right edge');
        check(tr.left>=lr.left-1, label+': tooltip overflows left edge');
      }
    }
  } else {
    check(!btn, label+': unexpected button when not offered');
  }
};

verifyHeading(sections[0], false, true, 'running');
verifyHeading(sections[1], true, true, 'paused-with-jobs');
verifyHeading(sections[2], true, true, 'paused-empty');
verifyHeading(sections[3], true, false, 'paused-stale');

// Clicking Pause and Play sends the exact acts and never folds the server.
asked.length=0;
sections[0].querySelector('button.qpause').click();
sections[1].querySelector('button.qpause').click();
check(sections[0].dataset.open==='true' && sections[1].dataset.open==='true', 'clicking pause/play folded the server');
check(asked.some(([c,a])=>c==='an_act_on_a_job'&&a&&a.act==='pause-the-queue'&&a.from==='s1'), 'Pause button did not send pause-the-queue for s1');
check(asked.some(([c,a])=>c==='an_act_on_a_job'&&a&&a.act==='resume-the-queue'&&a.from==='s2'), 'Play button did not send resume-the-queue for s2');

// Folding hides rows but keeps Paused in the folded summary and keeps the Play button.
sections[1].querySelector('button.qmach').click();
check(sections[1].dataset.open==='false' && box(sections[1].querySelector('.qmrows')).height===0, 'folding did not hide rows');
const foldedTag=sections[1].querySelector('.qm2.shut .qpaused');
check(foldedTag && box(foldedTag).height>0 && lines(foldedTag)===1, 'folded heading lost inline Paused');
check(box(sections[1].querySelector('button.qpause')).height>0, 'folded heading lost Play button');

// Foot line fits and has no heading menu clause.
const foot=qlist.querySelector('.qfoot');
check(foot && !foot.textContent.includes('Pause queue'), 'foot line still mentions Pause queue');
check(foot && foot.scrollWidth<=foot.clientWidth+1, 'foot line overflows horizontally');

"#);
    }
}

#[test]
fn want_2_the_camera_control_draws_in_both_faces_and_greys_cleanly() {
    for (finding, window) in [("want2-cam-wide", (1280, 760)), ("want2-cam-narrow", (681, 760))] {
        draw_keeping(finding, window, &["render-settings.js"], r#"
import * as rs from './render-settings.js';
host.style.display='none';
const cols=document.createElement('div');cols.className='cols';cols.style.cssText='width:100%;padding:16px;box-sizing:border-box';document.body.prepend(cols);
const col=document.createElement('div');col.className='col';cols.append(col);
const base={file_bytes:[47,97]};

// 1. Untouched file camera with markers (italic + grey hint).
const g1=document.createElement('div');g1.className='grp';col.append(g1);
rs.theCameraInto(g1,'s1',{...base,camera:{label:'Camera',shown:'Cam_Wide',is_the_users:false,choices:['Cam_Close','Cam_Wide'],hand_back_to:null,no_cameras:null,markers_line:'Timeline markers switch cameras.',markers_line_is_the_files:true,greyed:false}});
const b1=g1.querySelector('[data-box="camera-field"]'), h1=g1.querySelector('[data-box="camera-markers"]');
check(b1 && getComputedStyle(b1).fontStyle==='italic', 'untouched camera is not italic');
check(h1 && h1.classList.contains('flat') && h1.textContent==='Timeline markers switch cameras.', 'untouched marker hint wrong');
check(!g1.querySelector('[data-box="camera-cross"]'), 'untouched camera has a cross');
check(box(b1).right <= innerWidth + 1, 'untouched camera overflows window');

// 2. Chosen camera over markers (upright bold + cross + amber hint).
const g2=document.createElement('div');g2.className='grp';col.append(g2);
rs.theCameraInto(g2,'s1',{...base,camera:{label:'Camera',shown:'Cam_Close',is_the_users:true,choices:['Cam_Close','Cam_Wide'],hand_back_to:{lead:'Back to the file’s value:',values:['Cam_Wide']},no_cameras:null,markers_line:'Overrides camera markers for this render.',markers_line_is_the_files:false,greyed:false}});
const b2=g2.querySelector('[data-box="camera-field"]'), c2=g2.querySelector('[data-box="camera-cross"]'), h2=g2.querySelector('[data-box="camera-markers"]');
check(b2 && getComputedStyle(b2).fontStyle==='normal' && Number(getComputedStyle(b2).fontWeight)>=600, 'chosen camera is not upright bold');
check(c2 && box(c2).width>0 && box(c2).left>=box(b2).right-1, 'cross missing or overlapping dropdown');
check(h2 && !h2.classList.contains('flat') && h2.textContent==='Overrides camera markers for this render.', 'overridden marker hint wrong');
check(box(c2).right <= innerWidth + 1 && box(h2).right <= innerWidth + 1, 'chosen camera row overflows window');

// 3. Greyed (multi-scene): label visible at 0.45 opacity, dropdown hidden.
const g3=document.createElement('div');g3.className='grp greyed';col.append(g3);
rs.theCameraInto(g3,'s1',{...base,camera:{label:'Camera',shown:null,is_the_users:false,choices:[],hand_back_to:null,no_cameras:null,markers_line:null,markers_line_is_the_files:true,greyed:true}});
const pick3=g3.querySelector('.pick');
check(pick3 && getComputedStyle(pick3).visibility==='hidden', 'greyed camera dropdown is not hidden');

// 4. Zero cameras: No cameras reading, no dropdown.
const g4=document.createElement('div');g4.className='grp';col.append(g4);
rs.theCameraInto(g4,'s1',{...base,camera:{label:'Camera',shown:null,is_the_users:false,choices:[],hand_back_to:null,no_cameras:'No cameras',markers_line:null,markers_line_is_the_files:true,greyed:false}});
check(g4.querySelector('[data-box="camera-empty"]')?.textContent==='No cameras' && !g4.querySelector('[data-box="camera-field"]'), 'No cameras state wrong');
"#);
    }
}

/// **Mac test copy 2026-12-01, note 1: hovering a Queue server heading fills
/// the entire `.qmach-wrap` row edge-to-edge behind `.qpause`**, in both light
/// and dark themes, instead of stopping at `button.qmach`'s right edge, while
/// hovering `.qpause` alone leaves the heading row unhovered.
#[test]
fn mac_note_1_queue_heading_hover_fills_the_whole_row_behind_pause() {
    draw("Mac-2026-12-01-Note-1", (1280, 760), r#"
import './the-queue.js';
host.style.display='none';
const view=document.createElement('div');
view.style.cssText='width:100%;height:100%;display:flex;flex-direction:column';
document.body.prepend(view);
window.__TAURI__.core.invoke=(command)=>Promise.resolve(command==='the_pane_layout'?{seams:[]}:null);
screen('queue').itIsDrawn(view);
tell('queue:the-queue',{
  theHeading:'Queue',
  lineCount:'3',
  line0Server:'s1', line0Name:'A4000', line0Badge:'b1', line0Rendering:'0', line0Waiting:'1', line0PauseOffered:'yes',
  line1Server:'s2', line1Name:'Vast 5060', line1Badge:'b2', line1Rendering:'1', line1Waiting:'2', line1PauseOffered:'yes', line1Paused:'yes',
  line2Server:'s3', line2Name:'Offline box', line2Badge:'b3', line2LastSeen:'1762900000',
  rowCount:'1',
  row0Job:'j1', row0Line:'0', row0Name:'Shot_010', row0Grip:'yes',
  entryJob:'j1',
  renderingWord:'rendering', waitingWord:'waiting', notUpdatingWord:'Not updating', lastSeenWord:'last seen',
  whatDraggingDoes:'Drag a row to reorder its server’s queue, or a group’s heading to move the group.',
  andTheRowsOwnMenu:'Right-click a row for', moveToTheTop:'Move to the top of the queue',
  pauseQueueTip:'Finish the current job and hold upcoming jobs',
  resumeQueueWord:'Resume queue',
  pausedWord:'Paused',
});

// Mirror every loaded :hover rule into [data-test-hover] in exact stylesheet
// order (same (0,1,0) specificity as :hover) so computed styles reflect real
// hover matching without a live mouse pointer.
const mirrored=[];
const collect=(rules)=>{
  for(const rule of rules){
    if(rule.type===CSSRule.IMPORT_RULE && rule.styleSheet){
      collect(rule.styleSheet.cssRules);
    } else if(rule.type===CSSRule.MEDIA_RULE){
      if(window.matchMedia(rule.conditionText).matches) collect(rule.cssRules);
    } else if(rule.type===CSSRule.STYLE_RULE && rule.selectorText.includes(':hover')){
      mirrored.push(rule.selectorText.replaceAll(':hover','[data-test-hover]')+'{'+rule.style.cssText+'}');
    }
  }
};
for(const sheet of document.styleSheets) collect(sheet.cssRules);
check(mirrored.length>10,'failed to read :hover rules from loaded stylesheets: '+mirrored.length);
const hoverSheet=document.createElement('style');
hoverSheet.textContent=mirrored.join('\n');
document.head.append(hoverSheet);

const probeColor=(expr)=>{
  const p=document.createElement('div');
  p.style.backgroundColor=expr;
  document.body.append(p);
  const c=getComputedStyle(p).backgroundColor;
  p.remove();
  return c;
};
const SUNK=probeColor('var(--sunk)');
const SEL=probeColor('var(--sel)');
const INK=probeColor('var(--ink)');
const TRANSPARENT='rgba(0, 0, 0, 0)';
check(SUNK!==SEL,'sunk and sel resolved to the same colour: '+SUNK);

const qlist=view.querySelector('.qlist');
const sections=[...view.querySelectorAll('section.qmgroup')];
check(sections.length===3,'expected 3 server sections, got '+sections.length);

for(const [idx, label, hasBtn, isPaused] of [[0,'running',true,false],[1,'paused',true,true],[2,'stale',false,false]]){
  const wrap=sections[idx].querySelector('.qmach-wrap');
  const head=sections[idx].querySelector('button.qmach');
  const btn=sections[idx].querySelector('button.qpause');
  check(Boolean(btn)===hasBtn, label+': unexpected pause button presence');

  // Unhovered: wrap carries --sunk, inner button is transparent.
  check(getComputedStyle(wrap).backgroundColor===SUNK, label+': unhovered wrap is '+getComputedStyle(wrap).backgroundColor+', want '+SUNK);
  check(getComputedStyle(head).backgroundColor===TRANSPARENT, label+': unhovered button.qmach is '+getComputedStyle(head).backgroundColor+', want transparent');

  // Hovering the fold heading fills the entire .qmach-wrap row edge-to-edge
  // behind .qpause, with button.qmach staying transparent.
  head.setAttribute('data-test-hover','');
  const wr=box(wrap), lr=box(qlist);
  check(wr.left<=lr.left+1 && wr.right>=lr.right-1, label+': hovered wrap does not span full list width');
  check(getComputedStyle(wrap).backgroundColor===SEL, label+': hovered heading wrap is '+getComputedStyle(wrap).backgroundColor+', want '+SEL);
  check(getComputedStyle(head).backgroundColor===TRANSPARENT, label+': hovered button.qmach painted its own fill '+getComputedStyle(head).backgroundColor+' instead of transparent');
  if(btn){
    const br=box(btn);
    check(br.right<wr.right, label+': wrap does not extend behind and past .qpause');
    check(getComputedStyle(btn).backgroundColor!==SEL, label+': .qpause blends into hovered row background');
  }
  head.removeAttribute('data-test-hover');

  // Hovering .qpause alone does NOT trigger the fold-heading hover.
  if(btn){
    btn.setAttribute('data-test-hover','');
    check(getComputedStyle(wrap).backgroundColor===SUNK, label+': hovering .qpause lit up .qmach-wrap to '+getComputedStyle(wrap).backgroundColor);
    check(getComputedStyle(head).backgroundColor===TRANSPARENT, label+': hovering .qpause painted button.qmach to '+getComputedStyle(head).backgroundColor);
    if(!isPaused){
      check(getComputedStyle(btn).color===INK, label+': hovering .qpause lost its ink highlight: '+getComputedStyle(btn).color);
    }
    btn.removeAttribute('data-test-hover');
  }
}
// Leave running and paused headings hovered for visual screenshot capture.
sections[0].querySelector('button.qmach').setAttribute('data-test-hover','');
sections[1].querySelector('button.qmach').setAttribute('data-test-hover','');
"#);
}

/// **Mac test copy 2026-12-01, note 2: opening and closing the Camera dropdown
/// (or any dropdown inside Render Settings' `.cols`) never shifts sibling
/// columns or settings horizontally**, never inflates `.cols.scrollHeight` or
/// `.cols.scrollWidth`, and never changes `.cols.clientWidth`, even with
/// classic scrollbars active at both 3-column (1280×760) and 2-column (681×760)
/// sizes.
#[test]
fn mac_note_2_opening_the_camera_dropdown_never_shifts_other_settings() {
    for (finding, window, narrow_sheet) in [
        ("Mac-2026-12-01-Note-2-wide", (1280, 760), false),
        ("Mac-2026-12-01-Note-2-narrow", (681, 760), true),
    ] {
        let script = format!(r#"
import * as rs from './render-settings.js';
host.style.display='none';

// Confirm classic scrollbars take real layout width in this run.
const probe=document.createElement('div');
probe.style.cssText='position:fixed;top:-9999px;width:100px;height:100px;overflow-y:scroll';
document.body.append(probe);
const sbWidth=probe.offsetWidth-probe.clientWidth;
probe.remove();
check(sbWidth>0,'expected classic scrollbar width > 0, got '+sbWidth);

const shell=document.createElement('div');
shell.className='app';
shell.innerHTML=`<div class="titlebar"><span class="nm">Smoozy</span></div>
  <div class="body"><div class="rail"></div><div class="main">
    <div class="sheetwrap" data-panel="set"><div class="sheet">
      <div class="shead"><div class="htitle"><h2>Render settings — kitchen_v14.blend</h2><div class="hdrow"><span class="hk">Blender</span><span class="sub">Read at 14:20 · Read again · Reset all</span></div></div></div>
      <div class="suscroll" id="rsbody"></div>
    </div></div>
  </div></div>`;
document.body.prepend(shell);
const sheet=shell.querySelector('.sheet');
if({narrow_sheet}){{ shell.dataset.narrow='s1 s2 s3 s4'; sheet.dataset.narrow='two'; }}
const body=shell.querySelector('#rsbody');

const buildPanel=(colsHeight, choices)=>{{
  body.replaceChildren();
  const cols=document.createElement('div');
  cols.className='cols';
  if(colsHeight!==null){{ cols.style.flex='none'; cols.style.height=colsHeight+'px'; }}

  const left=document.createElement('div'); left.className='col';
  left.innerHTML=`<div class="grp"><h3>Scene</h3><div class="boxes"><span class="box plain on"><i>✓</i><span>Scene</span></span></div></div>
    <div class="grp"><h3>Frames</h3><div class="set fromfile" data-box="range"><span class="k">Range</span><input class="fld w-list" value="1–250"></div></div>
    <div class="grp"><h3>View Layers</h3><div class="boxes"><span class="vlrow"><span class="box on"><i>✓</i><span class="vln"><span class="vlt">ViewLayer_Main</span></span></span></span></div></div>`;

  const mid=document.createElement('div'); mid.className='col';
  const rgrp=document.createElement('div'); rgrp.className='grp';
  rgrp.innerHTML=`<h3>Render</h3>
    <div class="set fromfile" data-box="samples"><span class="k">Samples</span><input class="fld w-num" value="128"></div>
    <div class="set fromfile" data-box="resolution"><span class="k">Resolution</span><span class="withunit"><input class="fld w-num" value="100"><span class="unit">%</span></span><span class="reading mono">1920 × 1080</span></div>
    <div class="set fromfile tall"><span class="k">Engine</span><span class="rads"><span class="rad on"><i></i><em>Cycles (file)</em></span><span class="rad"><i></i>Cycles</span><span class="rad"><i></i>EEVEE</span></span></div>
    <div class="set fromfile"><span class="k">Renders on</span><span class="seg"><button>GPU</button><button>CPU</button></span></div>`;
  rgrp.append(rs.theTextureLimit('s1',{{file_bytes:[47,97]}},{{label:'Texture Limit',whose:'the-files',value:'2048',hand_back_to:null}},[
    {{value:'0',said:'No Limit'}},{{value:'1024',said:'1024'}},{{value:'2048',said:'2048'}},{{value:'4096',said:'4096'}},
  ]));
  rs.theCameraInto(rgrp,'s1',{{
    file_bytes:[47,97],
    camera:{{
      label:'Camera', shown:choices[0], is_the_users:false, choices,
      hand_back_to:null, no_cameras:null, markers_line:null, markers_line_is_the_files:true, greyed:false,
    }}
  }});
  mid.append(rgrp);

  const right=document.createElement('div'); right.className='col';
  right.innerHTML=`<div class="grp"><h3>Output</h3><div class="set fromfile" data-box="output-format"><span class="k">Format</span><span class="reading">PNG</span></div></div>`;

  cols.append(left,mid,right);
  body.append(cols);
  const foot=document.createElement('div'); foot.className='sfoot';
  foot.innerHTML=`<div class="field"><label>Job name</label><input class="fake" value="kitchen_v14"></div><button class="btn">Render</button>`;
  body.append(foot);
  return {{cols, left, mid, right}};
}};

const measure=(cols, targets)=>({{
  cw: cols.clientWidth,
  ch: cols.clientHeight,
  sw: cols.scrollWidth,
  sh: cols.scrollHeight,
  rects: Object.fromEntries(targets.map(([k,el])=>{{ const r=box(el); return [k, {{l:r.left, w:r.width, t:r.top}}]; }})),
}});

const assertUnchanged=(tag, before, now)=>{{
  check(now.cw===before.cw, tag+': .cols.clientWidth changed '+before.cw+' -> '+now.cw);
  check(now.sh===before.sh, tag+': .cols.scrollHeight changed '+before.sh+' -> '+now.sh);
  check(now.sw===before.sw, tag+': .cols.scrollWidth changed '+before.sw+' -> '+now.sw);
  for(const k of Object.keys(before.rects)){{
    const b=before.rects[k], n=now.rects[k];
    check(Math.abs(n.l-b.l)<0.5, tag+': '+k+' shifted horizontally by '+(n.l-b.l).toFixed(2)+'px');
    check(Math.abs(n.w-b.w)<0.5, tag+': '+k+' changed width by '+(n.w-b.w).toFixed(2)+'px');
  }}
}};

const cams=['Cam_Main','Cam_Close','Cam_Wide','Cam_Overhead','Cam_Detail','Cam_Turntable'];

// Test 1: Natural non-scrolling Render Settings height (Camera near the bottom
// of .cols), plus a tight height where a downward list would overflow .cols.
for(const [caseLabel, colsHeight] of [['natural', null], ['tight-non-scrolling', 340]]){{
  const {{cols, left, mid, right}}=buildPanel(colsHeight, cams);
  check(getComputedStyle(cols).scrollbarGutter==='stable', caseLabel+': .cols lacks scrollbar-gutter: stable');
  const targets=[
    ['col0', left], ['col1', mid], ['col2', right],
    ['range', left.querySelector('[data-box="range"]')],
    ['samples', mid.querySelector('[data-box="samples"]')],
    ['resolution', mid.querySelector('[data-box="resolution"]')],
    ['output', right.querySelector('[data-box="output-format"]')],
  ];
  for(const boxName of ['camera-field', 'simplify-texture-limit-field']){{
    const face=mid.querySelector(`[data-box="${{boxName}}"]`);
    const ddl=face.parentNode.querySelector('.ddl');
    const before=measure(cols, targets);

    // Even raw unhiding (before placement) must never grow .cols scrollHeight
    // or shrink .cols.clientWidth.
    ddl.hidden=false;
    assertUnchanged(caseLabel+' '+boxName+' raw-unhide', before, measure(cols, targets));
    ddl.hidden=true;

    // Open via click: no column or setting moves horizontally.
    face.click();
    check(!ddl.hidden, caseLabel+' '+boxName+': dropdown did not open');
    assertUnchanged(caseLabel+' '+boxName+' opened', before, measure(cols, targets));

    // Verify dropdown sits cleanly aligned with its trigger and inside viewport.
    const fr=box(face), dr=box(ddl);
    check(dr.width>=fr.width-0.5, caseLabel+' '+boxName+': list narrower than trigger');
    check(dr.left>=-0.5 && dr.right<=innerWidth+0.5, caseLabel+' '+boxName+': list escaped viewport horizontally');
    check(dr.top>=-0.5 && dr.bottom<=innerHeight+0.5, caseLabel+' '+boxName+': list escaped viewport vertically');
    if(ddl.classList.contains('up')){{
      check(Math.abs((fr.top-4)-dr.bottom)<1.5, caseLabel+' '+boxName+': upward list gap wrong: '+(fr.top-dr.bottom).toFixed(2));
    }} else {{
      check(Math.abs((fr.bottom+4)-dr.top)<1.5, caseLabel+' '+boxName+': downward list gap wrong: '+(dr.top-fr.bottom).toFixed(2));
    }}
    if(ddl.classList.contains('left')){{
      check(Math.abs(dr.right-fr.right)<1.5, caseLabel+' '+boxName+': left-aligned list right edge drifted');
    }} else {{
      check(Math.abs(dr.left-fr.left)<1.5, caseLabel+' '+boxName+': list left edge drifted');
    }}

    // Close via click: still 0px delta.
    face.click();
    check(ddl.hidden, caseLabel+' '+boxName+': dropdown did not close');
    assertUnchanged(caseLabel+' '+boxName+' closed', before, measure(cols, targets));
  }}
}}

// Test 2: Scrolling .cols closes an open fixed dropdown cleanly.
{{
  const {{cols, mid}}=buildPanel(220, cams);
  const face=mid.querySelector('[data-box="camera-field"]');
  const ddl=face.parentNode.querySelector('.ddl');
  face.click();
  check(!ddl.hidden, 'scroll-close: dropdown did not open');
  cols.scrollTop=20;
  cols.dispatchEvent(new Event('scroll'));
  check(ddl.hidden, 'scroll-close: scrolling .cols did not close the open dropdown');
}}
"#);
        draw_with_scrollbars(finding, window, &["render-settings.js"], &script);
    }
}

// Creator's sidebar choice A, 2026-12-16: real row builder at all three widths.
#[test]
fn the_sidebar_has_one_fixed_status_slot() {
    for (window, name) in [((1280,800),"sidebar-1280"),((900,600),"sidebar-900"),((740,560),"sidebar-740")] {
        let script = r#"
import { aServerRow } from './the-rail.js';
host.style.display='none';
const shell=app(innerWidth<=780?'s1 s2 s3 s4':innerWidth<=900?'s1 s2 s3':'');shell.style.cssText='height:100%;width:100%;grid-template-rows:minmax(0,1fr)';
const body=document.createElement('div');body.className='body';shell.append(body);
const nav=document.createElement('nav');nav.className='rail';body.append(nav);
const main=document.createElement('main');main.className='main';body.append(main);
const section=document.createElement('div');section.className='rsec';nav.append(section);
const states=[
 {name:'Idle',badge:'b1'},
 {name:'Rendering',badge:'b2',dot:{rendering:true,said:'Rendering'},render_progress:31},
 {name:'Paused with jobs waiting',badge:'b3',paused:'Queue paused',dot:{rendering:true,said:'Rendering'},render_progress:31},
 {name:'Transfers',badge:'b4',activities:[{kind:'upload',said:'Uploading'},{kind:'download',said:'Downloading'}]},
 {name:'Setting up',badge:'b5',activities:[{kind:'setup',said:'Setting up'}]},
 {name:'Reconnecting',badge:'b6',dot:{reconnecting:true,said:'Reconnecting…'}},
 {name:'Away',badge:'b7',away:true},
 {name:'No colour'},
 {name:'A long server name with enough words to fill the whole sidebar',badge:'b8'},
 {name:'Needs your answer',badge:'b1',needs_answer:'Needs your answer',paused:'Queue paused'},
 {name:'Unknown progress',badge:'b2',dot:{rendering:true,said:'Rendering'}},
];
const rows=states.map((s,i)=>{const r=aServerRow({...s,server:'s'+i});section.append(r);return r;});
rows[1].setAttribute('aria-current','true');
for(const [i,row] of rows.entries()) {
 const slots=row.querySelectorAll('.rstatus'),slot=slots[0];
 check(slots.length===1,'row '+i+' has '+slots.length+' slots');
 check(row.querySelectorAll('.badge').length===1,'missing identity square');
 const r=box(row),b=box(slot);
 check(b.left>=r.left+2&&b.right<=r.right-2&&b.top>=r.top+2&&b.bottom<=r.bottom-2,'slot leaves row or covers focus outline '+i);
 if(innerWidth>780) check(b.width===16,'slot is not 16 pixels');
 if(innerWidth<=780) {const square=box(row.querySelector('.badge'));check(b.left>square.left&&b.top>square.top,'badge is not bottom-right');}
 if(i<rows.length-1) check(b.bottom<box(rows[i+1]).top,'badge overlaps next row');
 if(slot.querySelector('svg')&&!slot.classList.contains('unknown')) check(getComputedStyle(slot.querySelector('svg')).animationName==='none','a known status moves');
}
check(rows[2].querySelector('.rstatus').classList.contains('paused'),'paused loses priority');
check(rows[9].querySelector('.rstatus').classList.contains('ask'),'answer loses priority');
check(rows[7].querySelector('.badge').classList.contains('neutral'),'no neutral square');
check(getComputedStyle(rows[6].querySelector('.badge')).opacity>=.6,'away square too dim');
check(rows[1].title.includes('31%'),'progress missing from hover');
check(rows[2].querySelector('.rstatus').getAttribute('aria-label').includes('Queue paused'),'pause absent from name');
const target=rows[8], beforeName=box(target.querySelector('.lbl')), beforeSlot=box(target.querySelector('.rstatus'));
const replacement=aServerRow({...states[8],server:'new',activities:states[3].activities,paused:'Queue paused'});target.replaceWith(replacement);
for (const [before,after] of [[beforeName,box(replacement.querySelector('.lbl'))],[beforeSlot,box(replacement.querySelector('.rstatus'))]]) {
 check(Math.abs(before.left-after.left)<.01&&Math.abs(before.width-after.width)<.01,'name or slot changes size with state');
}
const unknown=rows[10].querySelector('.rstatus svg');
check(getComputedStyle(unknown).animationName===(matchMedia('(prefers-reduced-motion: reduce)').matches?'none':'rail-turn'),'unknown progress motion wrong');
"#;
        draw_in(name,window,&["the-rail.js"],script,&[("light","light",&[]),("dark","dark",&[]),("reduced","light",&["--force-prefers-reduced-motion"])]);
    }
}

const STEADY_WINDOWS: [((u32, u32), &str); 3] = [
    ((1280, 800), ""),
    ((900, 600), "s1 s2 s3"),
    ((740, 560), "s1 s2 s3 s4"),
];

const STEADY_SHELL: &str = r#"
host.hidden=true;
const shell=app('MARKS');
shell.style.cssText='width:100%;height:100%;grid-template-rows:minmax(0,1fr)';
shell.innerHTML='<div class="body"><nav class="rail"></nav><main class="main"></main></div>';
const main=shell.querySelector('main');
const still=(after,before,label)=>{
  for (const axis of ['left','top','width','height']) {
    check(Math.abs(after[axis]-before[axis])<0.5,label+' '+axis+': '+before[axis]+' → '+after[axis]);
  }
};
const whole=(el)=>el.scrollWidth<=el.clientWidth+1;
"#;

#[test]
fn december_16_files_keeps_the_toolbar_still_and_has_one_row_tab_stop() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{}", r#"
const browser=document.createElement('div'); browser.className='files'; main.append(browser);
const encode=text=>Array.from(new TextEncoder().encode(text));
const path='/'+Array.from({length:9},(_,i)=>'sequence_'+i+'_with_a_long_name').join('/')+'/lighting';
const pathParts=path.slice(1).split('/');
const rowOf=(name,extra={})=>({...row(name),path:{shown:path+'/'+name,bytes:encode(path+'/'+name)},...extra});
const rows=[
  rowOf('shots',{icon:'folder',kind:'Folder',size:null}),
  rowOf('restricted',{icon:'folder',kind:'Folder',size:null,refusal:{said:words('Permission denied.'),dismiss:'Dismiss',the_row_is_dimmed:true}}),
  rowOf('wide_'+ 'lighting_pass_'.repeat(20)+'.blend',{saved_with:'5.0',is_a_blend:true}),
  rowOf('short.blend',{saved_with:'4.5',is_a_blend:true}),
  ...Array.from({length:76},(_,i)=>rowOf('frame_'+i+'.exr')),
];
const answer={folder:{shown:path,bytes:encode(path)}, listing:{is:'rows',rows}, headers, unavailable:[],
 path:pathParts.map((shown,i)=>({shown,here:i===pathParts.length-1,folder:{bytes:encode('/'+pathParts.slice(0,i+1).join('/'))}})),
 toolbar:{upload:'Upload…',download:'Download',new_folder:'New folder',rename:'Rename',cut:'Cut',copy:'Copy',
          delete:'Delete',refresh:'Refresh',render_settings:'Render settings…',check_dependencies:'Check dependencies…',
          go_to_projects:'Go to projects',projects:{shown:'/projects',bytes:encode('/projects')},one_chosen:words('1 selected')},
 bottom:{uploads_go_to:{pieces:[{said:'Uploads go to'},value(path)]},uploads_go_to_whole:path,
         what_is_in_the_folder:words('80 items'),free_space:words('1.2 TB free'),filter:'Filter this folder',
         show_hidden_files:{label:'Show hidden files',ticked:false}}};
window.__TAURI__.core.invoke=command=>Promise.resolve(command==='the_files_tab'?answer:command==='the_words_for_how_many_are_chosen'?words('80 selected'):null);
const tab=window.__tabs.find(one=>one.tab==='files');
tab.itIsDrawn(browser);
tab.itIsShowing('synthetic');
await Promise.resolve();
const get=selector=>browser.querySelector(selector);
const entries=()=>[...get('.flist').querySelectorAll('.frow:not(.fhead)')];
const sizes=()=>['.ftools','.flist','.selslot','.goslot','.ftools > .ib:last-child','.ffilter'].map(s=>box(get(s)||get('.ftools')));
const before=sizes();
const same=(label)=>sizes().forEach((size,i)=>still(size,before[i],label+' neighbour '+i));
check(entries().length===80&&entries().filter(r=>r.tabIndex===0).length===1,'file rows do not share one Tab stop');
check(getComputedStyle(get('.blendonly .mini')).visibility==='hidden','the blend action is visible with no selection');
entries()[2].click();
same('selecting a blend');
const picked=entries()[2], tag=picked.querySelector('.ver'), name=picked.querySelector('.fname-text');
check(getComputedStyle(get('.blendonly .mini')).visibility==='visible','the blend action is hidden for a blend');
check(getComputedStyle(tag).backgroundColor!==getComputedStyle(picked).backgroundColor,'the selected tag has no distinct chip');
check(box(tag).top<box(name).bottom&&box(tag).right<=box(name.parentElement).right+0.5,'the tag left its name line');
check(!whole(name)&&getComputedStyle(name).textOverflow==='ellipsis','the long name has no ellipsis');
check(Math.abs(box(picked).height-box(entries()[3]).height)<0.5,'a long blend row is taller');
entries()[0].click();
same('selecting a folder');
entries()[3].dispatchEvent(new MouseEvent('click',{bubbles:true,shiftKey:true}));
await Promise.resolve();
same('selecting several rows');
const chosen=entries()[0];
chosen.focus();
chosen.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowDown',bubbles:true,cancelable:true}));
check(document.activeElement===entries()[1]&&entries()[1].getAttribute('aria-label').includes('restricted, Folder'),'the refused row is skipped or has no spoken name');
check(entries()[1].tabIndex===0&&entries()[1].querySelector('.fx').tabIndex===0,'the refused row or its action cannot be reached');
document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowDown',bubbles:true,cancelable:true}));
check(document.activeElement===entries()[2]&&entries()[2].getAttribute('aria-label').includes('File, 2 MB'),'arrow focus or the spoken size was lost');
const crumbs=get('.crumbs'), here=get('.crumbs .here');
check(crumbs.scrollLeft>0&&get('.crumbstrip')?.hasAttribute('data-clipped'),'the cropped path has no leading fade');
check(box(here).right<=box(crumbs).right+0.5&&box(here).left>=box(crumbs).left&&whole(here),'the current folder is cropped');
const bar=get('.fbar'), counts=get('.fcounts')||bar.children[2];
check(counts.textContent.includes('80 items · 1.2 TB free')&&whole(counts)&&box(counts).right<box(get('.ffilter')).left,'the items and free space are cut');
check(!whole(bar.firstElementChild)&&getComputedStyle(bar.firstElementChild).textOverflow==='ellipsis','the upload path did not give way');
entries()[2].click();
"#).replace("MARKS", marks);
        draw("Dec-16-Files", window, &page);
    }
}

#[test]
fn december_16_transfers_keeps_the_speeds_stop_and_retry_link_still() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{A_TRANSFER}{}", r#"
import * as transfers from './transfers.js';
const view=document.createElement('div'); view.id='transfersview'; main.append(view);
screen('transfers').itIsDrawn(view);
const base={heading:'Transfers',caps:words('No speed limit'),settings:'Settings',show:'Show',
  every_server:'Every server',servers:[],showing:'',foot:words(''),the_rails_figure:''};
const longName='lighting_pass_'.repeat(24)+'.blend';
const clock=Date.now, startClock=clock(), every=window.setInterval;
let tick;
window.setInterval=callback=>{tick=callback;return 1;};
Date.now=()=>startClock;
const retry={tone:'amber2',words:words('Reconnecting…'),due_at:(startClock/1000+10).toString(),
  trying_again_in:'retrying in',trying_again_now:'retrying now',seconds:'s',link:{label:'Show in Finder',act:'files-on-your-computer'}};
const requests=(count)=>[
  aRequestOf('first',{count:words(count),files_toggle:{show:'Show files',hide:'Hide files',initially_open:true},
    files:[aFileOf('/renders/'+longName+'/frame_0012.exr')],lines:[retry]}),
  aRequestOf('second',{count:words('8 / 12'),files:[]}),
  aRequestOf('auto',{tag_class:'auto',tag:'Auto-download',arrow:'↓',job:'job1',job_link_label:'Open the job',
    name:{pieces:view.querySelector('.transfer-speeds')?[value(longName)]:[value(longName),{said:'·'},{said:'downloading as it renders'}]},
    live_status:'downloading as it renders',
    control:{act:'turn-off',label:'Turn off'},files:[]}),
];
const show=(upload,count,download='↓ 48.1 MB/s')=>transfers.theScreenIsDrawn({...base,
  upload_speed:upload,download_speed:download,speeds:words(upload,'·',download),requests:requests(count)});
show('↑ 9.9 MB/s','999 of 3,880 files');
const get=selector=>view.querySelector(selector);
const speedNodes=()=>[...view.querySelectorAll('.qhead .qsub.mono > span')].filter(el=>el.textContent!=='·');
const stops=()=>[...view.querySelectorAll('.rqh .mini')].filter(el=>el.textContent==='Stop');
const retryLink=()=>get('button[data-act="files-on-your-computer"]');
const beforeSpeeds=speedNodes().map(box);
const dot=()=>[...get('.transfer-speeds').children].find(node=>node.textContent==='·');
const beforeDot=box(dot());
const speedsReadTogether=()=>{
  const textBox=(node)=>{
    const range=document.createRange();
    range.selectNodeContents(node);
    return range.getBoundingClientRect();
  };
  const [upload,download]=speedNodes().map(textBox);
  const mark=textBox(dot());
  const before=mark.left-upload.right, after=download.left-mark.right;
  check(before>=-0.5&&before<=6,'upload text and dot are '+before+' pixels apart');
  check(after>=-0.5&&after<=6,'dot and download text are '+after+' pixels apart');
};
speedsReadTogether();
const beforeButtons=stops().map(box);
const beforeFilter=box(get('#tfilter'));
const beforeList=box(get('#tscroll'));
const beforeLink=box(retryLink());
check(beforeSpeeds.length===2&&beforeSpeeds.every(b=>b.width>0),'speeds do not have individual slots');
check(beforeButtons.length===2&&Math.abs(beforeButtons[0].left-beforeButtons[1].left)<0.5,'Stop buttons do not line up across rows');
get('.transfer-files-toggle').click();
still(box(stops()[0]),beforeButtons[0],'Stop after hiding files');
get('.transfer-files-toggle').click();
show('↑ 102.4 MB/s','1,204 of 3,880 files');
speedNodes().forEach((node,i)=>still(box(node),beforeSpeeds[i],'speed '+i));
still(box(dot()),beforeDot,'speed separator');
speedsReadTogether();
stops().forEach((node,i)=>still(box(node),beforeButtons[i],'Stop '+i));
still(box(get('#tfilter')),beforeFilter,'server filter');
still(box(get('#tscroll')),beforeList,'request list');
const countdown=get('.req .rqs .tnum');
check(countdown.textContent.includes('10s'),'the retry test did not start at ten seconds');
Date.now=()=>startClock+1000;
tick();
check(countdown.textContent.includes('9s'),'the retry ticker did not reach nine seconds');
still(box(retryLink()),beforeLink,'Show in Finder at nine seconds');
Date.now=()=>startClock+10000;
tick();
check(countdown.textContent==='retrying now','the retry ticker did not reach its due time');
still(box(retryLink()),beforeLink,'Show in Finder when due');
Date.now=clock;
window.setInterval=every;
const linked=get('[data-request="auto"] .golink'), file=get('.tf .tn-text')||get('.tf .tn');
for(const [el,label] of [[linked,'job'],[file,'file']]) {
  check(box(el).width>0&&!whole(el)&&getComputedStyle(el).textOverflow==='ellipsis',label+' does not shorten with an ellipsis');
  el.dispatchEvent(new Event('mouseenter'));
  check(el.closest('[title]').title.includes(longName),label+' has no full label on hover');
}
const status=get('.rqlive');
check(status?.textContent==='downloading as it renders'&&whole(status),'the live download state is truncated');
const start=get('time.rqstarted');
const local=new Date(start.dateTime).toLocaleString(undefined,{day:'numeric',month:'short',hour:'2-digit',minute:'2-digit',hourCycle:'h23'});
check(start.textContent==='Started '+local,'unexpected start label: '+start.textContent);
"#).replace("MARKS", marks);
        draw_keeping("Dec-16-Transfers", window, &["transfers.js"], &page);
    }
}

#[test]
fn december_16_history_keeps_frames_and_elapsed_time_whole() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{}", r#"
import './the-history.js';
screen('history').itIsDrawn(main);
tell('history:the-history',{
  theHeading:'History',theJobsFigure:'2',theJobsWord:'jobs',theFilter:'Filter',hrowCount:'2',hrowChosen:'a',
  hrow0Job:'a',hrow0Name:'lighting_pass_'.repeat(20),hrow0Server:'Render box',hrow0Scene:'Scene',
  hrow0Frames:'240',hrow0Of:'240',hrow0HowLong:'2h 14m',hrow0Ending:'Done',hrow0When:'1792592528',
  hrow1Job:'b',hrow1Name:'test.blend',hrow1Server:'Render box',hrow1Frames:'18',hrow1Of:'540',
  hrow1HowLong:'12m',hrow1Ending:'Unknown if started',hrow1When:'1792592528',
});
const numbers=[...main.querySelectorAll('.hnum')];
check(numbers.length===4&&numbers[0].textContent==='240/240'&&numbers[1].textContent==='2h 14m','the history fixture did not draw');
const right=box(numbers[0]).right;
for (const value of numbers) {
  check(whole(value)&&Math.abs(box(value).right-right)<0.5,value.textContent+' is clipped or misaligned');
}
const scroll=main.querySelector('.qscroll');
check(whole(scroll),'History scrolls sideways');
"#).replace("MARKS", marks);
        draw_keeping("Dec-16-History", window, &["the-history.js"], &page);
    }
}

// ── UI audit, 2026-12-16: Render settings, the dependency check, Set up and a
// server's page ─────────────────────────────────────────────────────────────
//
// `Audits/Build/Brief — Render settings, Dependency check and Set up steady
// and roomy, 2026-12-16.md`. Each check names its item in the brief. Every
// one failed on the page as it stood before (`SMOOZY_UI_SIZE_WEB` pointed at
// a copy of `web/` from before), as the report records. Names are made up.

/// Render settings' panel inside the server's view, as `web/a-server.js`
/// frames it, with the real header, foot and the panel mark.
const DEC_16_SETTINGS: &str = r#"
main.innerHTML='<div id="machineview"><div class="sheetwrap" data-panel="set"><div class="sheet"><div class="shead"><div class="htitle"></div><span class="grow"></span></div><div class="suscroll"></div></div></div></div>';
const sheet=main.querySelector('.sheet'), body=sheet.querySelector('.suscroll');
rs.theHeaderIsDrawn('s1',{title:{lead:'Render settings —',values:['kitchen_final.blend']},blender:'Blender',the_version_control_is_drawn:false,
 no_blender:[],read_at:[{lead:'checked at',values:['18:42'],rest:''}],a_reading_stands:true,read_the_file:'Read the file',read_again:'Read again',reset_all:'Reset all to file values',
 the_read_is_offered:true,the_read_is_underway:false,the_mismatch:null,the_pick_line:null,the_version_line_held:[],the_search_marks:[]},sheet.querySelector('.htitle'));
const band=document.createElement('p');band.className='noread';band.textContent='This file\'s scripts will run on the server.';body.append(band);
const cols=document.createElement('div');cols.className='cols';body.append(cols);
const longFolder='kitchen_interior_final_lighting_pass_v12_approved_by_client_and_director_final_final';
cols.innerHTML='<div class="col"><div class="grp"><h3>Scene</h3><div class="boxes"><span class="box plain on"><i>✓</i><bdi>Interior — main camera move with the long dolly shot</bdi></span><span class="box plain on"><i>✓</i><bdi>Exterior night with volumetric fog and rain</bdi></span><span class="box plain"><i></i><bdi>Turntable</bdi></span>'
 +'<span class="box plain allsc"><i></i><bdi>All scenes</bdi><span class="tag">2 scenes ticked: 2 jobs. Each uses its own settings; only the frame range is shared.</span></span></div></div>'
 +'<div class="grp"><h3>Frames</h3><div class="set"><span class="k">Range</span><input class="fld w-list" value="1–240"><span class="after"><b>240</b> frames</span></div></div></div>'
 +'<div class="col">'+'<div class="grp"><h3>Render</h3><div class="set"><span class="k">Samples</span><input class="fld w-num" value="4096"></div></div>'.repeat(5)+'</div>'
 +'<div class="col"><div class="grp"><h3>Output files</h3><p class="bar-note" data-box="the-jobs-folder">In <b><bdi dir="ltr"><bdi dir="ltr">/workspace</bdi>/<bdi dir="ltr">smoozy</bdi>/<bdi dir="ltr">jobs</bdi>/<bdi dir="ltr">'+longFolder+'</bdi></bdi></b>, in a folder for this job.</p></div></div>';
const theFootSays={name_this_job:'Name this job',the_job_name:'kitchen_final',where_the_name_shows:'Shows in the queue and names its folder',download_as_they_render:'Download frames as they render',the_download_is_on:true,
 the_format_summary:[{lead:'',values:['480 files, EXR and 240 files, PNG'],rest:''}],submitting_is_offered:true,
 render_one_frame_first:'Render one frame first',the_first_frame_is_asked_for:false,the_telegram_line_is_drawn:true,telegram:'Telegram',
 the_reporting_choices:[{value:'minutes',said:'A picture every'}],the_reporting_choice:'minutes',the_reporting_control_reads:'A picture every',the_minutes_between_pictures:'10',minutes_between_pictures:'Minutes',minutes:'minutes'};
const theFootReads=(control,busy)=>{const old=body.querySelector('.sfoot');const foot=rs.theFoot('s1',{...theFootSays,the_render_control:control,the_submission_is_underway:busy});if(old)old.replaceWith(foot);else body.append(foot);return foot;};
theFootReads([{lead:'Render',values:['360'],rest:'frames'}],false);
panes.thePagesAreMarked();
"#;

#[test]
fn december_16_render_settings_keeps_its_words_whole_and_render_still() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{DEC_16_SETTINGS}{}", r#"
// Item 1: All scenes never breaks inside a word; the tag wraps beside it.
const all=cols.querySelector('.allsc'), name=all.querySelector('bdi'), tag=all.querySelector('.tag');
check(box(name).height<1.5*parseFloat(getComputedStyle(name).lineHeight),'All scenes takes '+Math.round(box(name).height/parseFloat(getComputedStyle(name).lineHeight))+' lines');
check(box(tag).left>=box(name).right,'the tag is not beside All scenes');
// Item 2: a long job folder wraps inside its column; nothing scrolls sideways.
const folder=cols.querySelector('[data-box="the-jobs-folder"]');
check(whole(cols),'the settings scroll sideways by '+(cols.scrollWidth-cols.clientWidth)+' pixels');
check(box(folder).right<=box(folder.closest('.col')).right+0.5,'the job folder runs past its column');
// Items 3 and 4: Render keeps one place and one size, whatever it says and while it sends.
let first=null;
for (const control of [[{lead:'Render',values:[],rest:''}],[{lead:'Render',values:['1'],rest:'frame'}],[{lead:'Render',values:['360'],rest:'frames'}],[{lead:'Render',values:['12,000'],rest:'frames'}],
  [{lead:'Render',values:['3'],rest:'jobs,'},{lead:'',values:['12,000'],rest:'frames'}],[{lead:'Waiting for upload',values:[],rest:''}],[{lead:'Submit one frame first',values:[],rest:''}]]) {
  for (const busy of [false,true]) {
    const render=theFootReads(control,busy).querySelector('[data-box="render"]');
    const label=render.textContent+(busy?' (sending)':'');
    if (!first) first=box(render); else still(box(render),first,'Render reading '+label);
    check(render.scrollWidth<=render.clientWidth+1,'Render is too narrow for '+label);
  }
}
// Item 5: the frame count's digits are even-width, so frames does not move.
const after=cols.querySelector('.set .after'), figure=after.querySelector('b');
const wordAt=()=>{const r=document.createRange();r.selectNodeContents(after.lastChild);return r.getBoundingClientRect().left;};
const was=wordAt();figure.textContent='120';
check(Math.abs(wordAt()-was)<0.5,'frames moved '+(wordAt()-was).toFixed(1)+' pixels as 240 became 120');
"#).replace("MARKS", marks);
        draw_keeping("Dec-16-Render settings", window, &["render-settings.js"], &format!("import * as rs from './render-settings.js';\nimport * as panes from './panes.js';\n{page}"));
    }
}

#[test]
fn december_16_a_short_panel_scrolls_as_one() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{DEC_16_SETTINGS}{}", r#"
// Item 9: where the room between the header and the foot is under 220
// pixels, the panel scrolls as one; above it, the middle scrolls between a
// pinned header and foot.
const head=sheet.querySelector('.shead'), foot=body.querySelector('.sfoot');
const room=sheet.clientHeight-box(head).height-box(band).height-box(foot).height;
const short=(sheet.dataset.narrow||'').split(' ').includes('short');
check(short===(room<220),'the panel is '+(short?'':'not ')+'marked short with '+Math.round(room)+' pixels between its header and foot');
if (short) {
  check(cols.scrollHeight<=cols.clientHeight+1,'the settings still scroll inside the panel');
  check(sheet.scrollHeight>sheet.clientHeight,'the panel does not scroll');
  sheet.scrollTop=sheet.scrollHeight;
  check(box(head).bottom<=box(sheet).top+0.5,'the header did not scroll away');
  check(Math.abs(box(foot).bottom-box(sheet).bottom)<1,'the foot is not at the end of the panel');
} else {
  check(sheet.scrollHeight<=sheet.clientHeight+1,'the panel scrolls as a whole with room to spare');
  check(Math.abs(box(foot).bottom-box(sheet).bottom)<1.5&&Math.abs(box(head).top-box(sheet).top)<1.5,'the header or the foot is not pinned: '+[box(head).top,box(sheet).top,box(foot).bottom,box(sheet).bottom].join(', '));
}
// The dependency check: its list keeps its own scroll, the panel's height
// less its foot, so at the panel's end the list and the foot fill it.
const chk=document.createElement('div');chk.className='sheetwrap';chk.dataset.panel='chk';sheet.parentNode.after(chk);sheet.parentNode.hidden=true;
chk.innerHTML='<div class="sheet"><div class="cktabs"></div><div class="shead"><div class="htitle"><h2>Dependencies — kitchen_final.blend</h2><p class="sub">Checked at 18:40 with Blender 5.3.0</p></div></div><div class="suscroll"><div class="cstate"><p><b>Connection lost.</b> Check incomplete.</p><p>2 search folders could not be read; is a drive disconnected?</p></div><div class="ctools"><span class="cfold">Searched ~/Projects ~/Textures and 2 more.</span><span class="grow"></span><button class="lnk">Search folders…</button></div><div class="rows">'
 +'<div class="row"><span class="what"><span class="nm">wood_floor_diffuse_8k.png</span><span class="loc">//textures/wood_floor_diffuse_8k.png</span></span><span class="sz">12 MB</span><span class="acts"></span></div>'.repeat(30)
 +'</div><div class="cfoot"><span class="grow"></span><button class="btn">Upload 3 files</button></div></div></div>';
panes.thePagesAreMarked();
const csheet=chk.querySelector('.sheet'), rows=chk.querySelector('.rows'), cfoot=chk.querySelector('.cfoot');
if ((csheet.dataset.narrow||'').split(' ').includes('short')) {
  check(rows.scrollHeight>rows.clientHeight,'the dependency list stopped scrolling by itself');
  check(Math.abs(box(rows).height-(csheet.clientHeight-box(cfoot).height))<1,'the list is '+box(rows).height+' high in a panel of '+csheet.clientHeight+' with a foot of '+box(cfoot).height);
  csheet.scrollTop=csheet.scrollHeight;
  check(Math.abs(box(cfoot).bottom-box(csheet).bottom)<1.5&&Math.abs(box(rows).top-box(csheet).top)<1.5,'at the panel\'s end the list and the foot do not fill it: '+[box(rows).top,box(csheet).top,box(cfoot).bottom,box(csheet).bottom].join(', '));
} else {
  check(Math.abs(box(cfoot).bottom-box(csheet).bottom)<1,'the dependency check\'s foot is not pinned');
}
"#).replace("MARKS", marks);
        draw_keeping("Dec-16-Short panel", window, &["render-settings.js"], &format!("import * as rs from './render-settings.js';\nimport * as panes from './panes.js';\n{page}"));
    }
}

#[test]
fn december_16_the_dependency_check_names_tabs_whole_and_holds_its_rows_still() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{}", r#"
main.innerHTML='<div id="machineview"><div class="sheetwrap" data-panel="chk"><div class="sheet"><div class="cktabs" role="tablist"></div><div class="shead"><div class="htitle"></div></div><div class="suscroll"></div></div></div></div>';
const sheet=main.querySelector('.sheet'), body=sheet.querySelector('.suscroll'), tabs=sheet.querySelector('.cktabs');
// Item 6: a short name reads whole where the panel has room; a tab is at
// most 320 pixels, and a name is cut in the middle only where needed, keeping
// its end and the grey folder that tells it apart.
const view=(n)=>({file:[n],said:{the_tabs_mark:''}});
const named=(name,start,end)=>({name,the_names_start:start,the_names_end:end,folder:'/workspace/projects',hover:'/workspace/projects/'+name});
const one=view(1);
const panel={tabs,words:{more:'more',close:'Close'},views:[one],shown:one,names:new Map([['1',named('kitchen_final.blend','kitchen_fi','nal.blend')]])};
ck.theTabRowIsDrawn(panel);
const start=tabs.querySelector('.kth');
check(start&&start.scrollWidth<=start.clientWidth+1,'kitchen_final.blend is cut with room to spare');
const many=[1,2,3,4,5,6].map(view);
panel.views=many;panel.shown=many[0];panel.names=new Map(many.map((v,i)=>[String(i+1),named('environment_set_dressing_kitchen_props_shelf_variant_'+i+'_v0034.blend','environment_set_dressing_kitchen_props_shelf_variant_'+i+'_','v0034.blend')]));
ck.theTabRowIsDrawn(panel);
for (const tab of tabs.querySelectorAll('.cktab')) {
  const end=tab.querySelector('.ktt'), folder=tab.querySelector('.ktf');
  check(end.scrollWidth<=end.clientWidth+1,'a long name lost its end');
  check(folder&&box(folder).width>0,'the folder that tells the names apart is gone');
  check(box(tab).width<=320.5,'a tab is '+box(tab).width+' wide');
}
// Item 7: while searching, the count holds the width of its whole, so the
// words after it, Stop and Search folders… stay still.
const bar=(n)=>{const b=ck.theTools('s1',{the_tools:{how_far:{pieces:[{said:'Searching your folders —'},{value:n},{said:'of'},{value:'3880'},{said:'done'}]},stop:'Stop',unreadable:[],search_folders:'Search folders…',searched:null}},{});body.replaceChildren(b);return b;};
const parts=(b)=>[...b.querySelectorAll('button,a')].map(box);
const was=parts(bar('1204'));
for (const n of ['12','3880','1']) parts(bar(n)).forEach((now,i)=>still(now,was[i],'with '+n+' searched, control '+i));
// Item 8: a row keeps its height when its upload starts and ends; its bar
// sits on the row's last line, beside the words, under the size.
const list=document.createElement('div');list.className='rows';body.replaceChildren(list);
const aRowOf=(up)=>ck.aRow('made-up',{the_table:{adds_a_row_with:'meta'}},{at:'0',name:'wood_floor_diffuse_8k.png',the_file_says:'//textures/wood_floor_diffuse_8k.png',kind:words('Image'),location:{pieces:[{value:'//textures/wood_floor_diffuse_8k.png'}]},notes:[],size:'12 MB',more:'More',more_items:[],upload_progress:up?{value:4,max:10}:null});
const before=aRowOf(false);list.append(before);const tall=box(before).height;
const going=aRowOf(true);before.replaceWith(going);
check(Math.abs(box(going).height-tall)<0.5,'a row grew '+(box(going).height-tall).toFixed(1)+' pixels when its upload started');
const bars=going.querySelector('.cprogress'), what=going.querySelector('.what');
check(bars&&box(bars).left>=box(what).right-0.5&&box(bars).bottom<=box(going).bottom+0.5&&box(bars).top>=box(going.querySelector('.sz')).bottom-0.5,'the upload bar is not on the row\'s last line beside its words');
check(going.textContent.includes('40%'),'the upload bar lost its share');
"#).replace("MARKS", marks);
        draw_keeping("Dec-16-Dependency check", window, &["the-dependency-check.js"], &format!("import * as ck from './the-dependency-check.js';\n{page}"));
    }
}

#[test]
fn december_16_set_up_keeps_its_card_inside_and_its_marks_still() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{}", r#"
const into=document.createElement('div');into.className='setup';main.append(into);
(window.__tabs||[]).find(t=>t.tab==='set-up').itIsDrawn(into);
const long='Unpacking nvidia-kernel-source-550 (550.127.05-0ubuntu0.22.04.1) over (535.183.01-0ubuntu0.22.04.1) and a lot more words to make it long';
const run=(soFar)=>su.theRunCardIsDrawn({this_server:'This server',dot:'busy',title:'Installing the GPU driver',the_state_is_underway:false,when_it_started:null,the_last_act_is_said_on_its_steps:true,
 steps:[{name:'Check what is installed',mark:'done',said:'done',colour:'stm-ok'},{name:'Install the GPU driver',mark:'now',the_figure:{so_far:soFar,of:'of',whole:'418 MB'}},{name:'Restart the server',said:'not started'}],
 server_output:'Server output',cancel:'Cancel setup',the_servers_newest_lines:['Preparing to unpack .../nvidia-driver-550_550.127.05-0ubuntu1_amd64.deb ...',long],which_lines_are_from_the_error_stream:[]},'s1');
// Item 12: the step's turning mark stays still as its figure grows.
run('9');const mark=box(into.querySelector('li.now .spin'));
run('212');still(box(into.querySelector('li.now .spin')),mark,'the step\'s turning mark');
// Item 10: one long line of server output never widens the tab; it is cut.
const scroll=into.querySelector('.suscroll'), card=into.querySelector('.sucard'), steps=into.querySelector('.steps'), log=into.querySelector('.log');
check(whole(scroll),'Set up scrolls sideways by '+(scroll.scrollWidth-scroll.clientWidth)+' pixels');
check(box(steps).right<=box(card).right+0.5&&box(log).right<=box(card).right+0.5,'the steps or the window run past the card');
const line=[...log.querySelectorAll('.qlines > span')].pop();
check(line.scrollWidth>line.clientWidth,'the long line is not cut');
if ('MARKS'.includes('s4')) check(Math.abs(box(log).width-box(steps).width)<0.5,'under the steps the window is not the card\'s width');
// Item 11: Install stands at least 8 pixels from its words.
const done=document.createElement('ul');done.className='sudid';card.append(done);
done.innerHTML='<li class="sumiss">Telegram reporting not installed <button type="button" class="mini">Install</button> <span class="stm">no restart</span></li><li>Telegram reporting not installed <button type="button" class="mini">Install</button></li>';
for (const li of done.children) {
  const r=document.createRange();r.setStart(li.firstChild,0);r.setEnd(li.firstChild,li.firstChild.textContent.trimEnd().length);
  const gap=box(li.querySelector('.mini')).left-r.getBoundingClientRect().right;
  check(gap>=8,'Install sits '+gap.toFixed(1)+' pixels from its words');
}
// Item 13: one turning mark size everywhere.
const sizes=[];
const btn=document.createElement('button');btn.className='btn uway';btn.innerHTML='<span class="uwl">Install</span><i class="spin"></i>';card.append(btn);sizes.push(box(btn.querySelector('.spin')).width);
const wk=document.createElement('button');wk.className='mini wk';wk.textContent='Check';card.append(wk);sizes.push(parseFloat(getComputedStyle(wk,'::after').width));
const rd=document.createElement('div');rd.className='sub rdline';rd.innerHTML='<i class="spin"></i>Reading';card.append(rd);sizes.push(box(rd.querySelector('.spin')).width);
sizes.push(box(into.querySelector('li.now .spin')).width);
check(new Set(sizes).size===1,'turning marks of '+sizes.join(', ')+' pixels');
"#).replace("MARKS", marks);
        draw_keeping("Dec-16-Set up", window, &["set-up.js"], &format!("import * as su from './set-up.js';\n{page}"));
    }
}

#[test]
fn december_16_a_servers_page_keeps_connected_on_its_first_line() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{}", r#"
// Item 14: a long name or address gives way with …, and Connected keeps the
// first line; the head is as tall as with short ones.
const head=(name,address)=>{const h=document.createElement('div');h.className='mhead';main.append(h);
 h.innerHTML='<div class="mtop"><h1><span class="badge b1"></span><span></span></h1><span class="addr mono selectable"></span><span class="mconnection"><button class="cbtn" type="button"><span class="sdot"></span>Connected</button></span></div><p class="mconnectnote" hidden></p><div class="hw"><span><b>4×</b> NVIDIA GeForce RTX 4090</span></div><div class="tabs"><button class="tab">Files</button><button class="tab">Set up</button></div>';
 h.querySelector('h1 span:last-child').textContent=name;h.querySelector('.addr').textContent=address;return h;};
const short=head('Night box','root@10.0.0.4:22');
const long=head('Render box A with a much longer name than anyone expects','root@ssh-4c8e1f0a9b2d.very-long-provider-hostname.example.com:22042');
const c=long.querySelector('.cbtn'), h1=long.querySelector('h1'), addr=long.querySelector('.addr');
check(box(c).top<box(h1).bottom&&box(c).bottom>box(h1).top,'Connected dropped under the name');
check(Math.abs(box(long).height-box(short).height)<0.5,'a long name makes the head '+(box(long).height-box(short).height).toFixed(1)+' pixels taller');
check(box(c).right<=box(long).right+0.5&&box(addr).right<=box(c).left,'the address runs under Connected');
for (const cut of [h1,addr]) check(getComputedStyle(cut).textOverflow==='ellipsis'&&cut.scrollWidth>cut.clientWidth||cut.scrollWidth<=cut.clientWidth,'a cut name or address shows no …');
"#).replace("MARKS", marks);
        draw("Dec-16-Server page", window, &page);
    }
}

#[test]
fn december_16_queue_wraps_and_keeps_its_readings_and_menu_steady() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{}", r#"
import './the-queue.js';
const view=document.createElement('div'); view.id='queueview'; main.append(view);
screen('queue').itIsDrawn(view);
const title='kitchen_lighting-preview.final-'.repeat(7)+'X'.repeat(150);
const path='/renders/'+('long_job_folder_'.repeat(20))+'/frames/####.exr';
const row=(at,line,name,state,grip=false)=>({
  ['row'+at+'Job']:'j'+at,['row'+at+'Line']:String(line),['row'+at+'Name']:name,
  ['row'+at+'State']:state,['row'+at+'Grip']:grip,
});
const said=(finishing,time,used)=>({
  theHeading:'Queue',lineCount:'2',renderingWord:'rendering',waitingWord:'waiting',pausedWord:'Paused',
  line0Server:'main',line0Name:'Render box A',line0Badge:'b1',line0Rendering:'1',line0Waiting:'38',line0PauseOffered:true,
  line1Server:'spare',line1Name:'Spare server for long test jobs',line1Badge:'b2',line1Rendering:'0',line1Waiting:'2',
  line1Paused:true,line1PauseOffered:true,
  rowCount:'40',...row(0,0,'Kitchen lighting',finishing?'Finishing':'Rendering'),
  row0StateIs:'run',row0StateHeld:finishing?'Rendering':'Finishing',
  ...row(1,1,'First frame','Needs your answer — first frame'),row1StateIs:'held',
  ...Object.assign({},...Array.from({length:38},(_,i)=>row(i+2,0,'Waiting job '+(i+1),'Waiting',true))),
  moveToTheTop:'Move to the top of the queue',
  entryJob:'j0',entryName:title,renderingNow:'Rendering now',progNowCount:'5',progNowAt:'40',
  progNow0Lead:'Frame',progNow0Value:'75/240',progNow1Value:'412/1024',progNow1Trail:'samples',progNow1Binds:true,
  progNow2Value:time,progNow2Trail:'left',progNow2Binds:true,progNow3Lead:'·',
  progNow4Lead:'Blender’s estimate',progNowEstimateFrom:'2',
  readingCount:'2',reading0Name:'VRAM',reading0Value:used+' / 24\u00a0GB',
  reading1Name:'Free disk',reading1Value:'412\u00a0GB',
  factCount:'1',fact0Name:'Writing to',fact0Value:path,fact0OpensFiles:true,fact0IsPath:true,
});
const get=selector=>view.querySelector(selector);
const textBox=(node)=>{
  const range=document.createRange(); range.selectNodeContents(node);
  return range.getBoundingClientRect();
};
const countLines=(node)=>{
  const range=document.createRange(); range.selectNodeContents(node);
  return new Set([...range.getClientRects()].filter(r=>r.width>0).map(r=>Math.round(r.top))).size;
};
tell('queue:the-queue',said(false,'~14m 20s','18.2'));
const name=get('.qmach > b'), paused=get('.qmgroup:nth-of-type(2) .qm2.open');
check(textBox(name).width<=box(name).width+0.5,'short server name was cut');
check(paused.textContent.includes('Paused')&&box(paused).height<=2*parseFloat(getComputedStyle(paused).lineHeight)+2,'paused summary wraps more than twice');
const state=get('[data-job="j1"] .qst');
check(state.textContent==='Needs your answer — first frame'&&whole(state),'the first-frame state overflows');
check(textBox(state).right<=box(state).right+1,'the first-frame state is cut');
const jobTitle=get('.qdh h2');
check(jobTitle.textContent===title&&jobTitle.querySelectorAll('wbr').length>=21,'title has no preferred breaks');
check(countLines(jobTitle)>1&&textBox(jobTitle).right<=box(jobTitle).right+1,'the title does not wrap in its column');
const pathLink=get('.facts .jflink');
check(pathLink.textContent===path&&countLines(pathLink)>1&&whole(get('.qdbody')),'Writing to scrolls sideways');
const readings=()=>[
  box(get('.pest').lastElementChild),box(get('.stat-line > span:nth-child(2)')),
  textBox(get('.stat-used').nextSibling),box(get('[data-job="j0"] .qn')),box(get('.prog .bar')),
];
const before=readings();
tell('queue:the-queue',said(true,'~1m','9.2'));
readings().forEach((after,i)=>still(after,before[i],['Blender estimate label','Free disk','VRAM total','job name','progress bar'][i]));
const scroll=get('.qscroll');
scroll.scrollTop=scroll.scrollHeight-scroll.clientHeight;
const at=scroll.scrollTop, length=scroll.scrollHeight;
const rowAtEnd=get('[data-job="j39"]');
const beforeRow=box(rowAtEnd);
const pointer={clientX:Math.round(beforeRow.left+42),clientY:Math.round(beforeRow.top+8)};
check(at>0&&beforeRow.top>=box(scroll).top&&beforeRow.bottom<=box(scroll).bottom+1,'the long list did not reach its last row');
rowAtEnd.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,button:2,...pointer}));
const menu=document.querySelector('.queue-ctx');
const placed=box(menu);
check(scroll.scrollTop===at&&scroll.scrollHeight===length,'the right-click moved the list');
still(box(rowAtEnd),beforeRow,'right-clicked row');
check(Math.abs(placed.left-pointer.clientX)<1,'menu opened away from the pointer horizontally');
const wanted=pointer.clientY+placed.height<=innerHeight-8?pointer.clientY:Math.max(8,pointer.clientY-placed.height);
check(Math.abs(placed.top-wanted)<1&&placed.bottom<=innerHeight-7.5,'menu did not open by the pointer inside the window');
menu.querySelector('button').dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true}));
check(!menu.isConnected&&document.activeElement===rowAtEnd&&scroll.scrollTop===at,'closing the menu lost the row or moved the list');
rowAtEnd.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,button:2,...pointer}));
"#).replace("MARKS", marks);
        draw_keeping("Dec-16-Queue and row menu", window, &[], &page);
    }
}

#[test]
fn december_16_server_rows_and_boxes_fit_the_window() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{}", r#"
import * as servers from './servers.js';
import './the-tab-key.js';
const name='Long server name for the lighting and compositing team';
const cards='4 × RTX 4090 Laptop GPU 16 GB with a long name';
const wordsOf=(lead,values=[])=>({lead,values});
const add={heading:'Add a server',host:'Host',host_placeholder:'Host, or paste the SSH command',port:'Port',
 username:'Username',username_placeholder:'root or ubuntu',key:'Key',name:'Name',optional:'optional',
 new_key:'New key…',colour:'Colour',the_port_starts_at:'22',the_eight:['b1','b2'],already_used:['b1'],
 picked_for_you:'b2',the_swatch_note:'Already used by another server.',choose_a_key:'Choose a key…',
 get_ready:'Get the server ready to render',install_blender:'Install the latest stable Blender',
 ticking_either:'Either option connects immediately.',cancel:'Cancel',add:'Add',add_and_set_up:'Add and set up',
 validation_words:['Host is required.','Port must be 1–65535.','Username is required.','Key is required.','Choose a usable key.']};
const none={rows:[],the_screens_own_name:'SSH keys'};
const row=(label,act,hover)=>({server:'s1',name,badge:'b2',the_work:[wordsOf('Rendering',[name])],
 the_hardware:{state:'last-seen',cards:true,in_the_list:wordsOf(cards),last_seen:wordsOf('last seen',['1765663200'])},
 the_connection:{label,act,on_hover:hover},the_menu:'',more:'More'});
let current=row('Connect','connect');
const answer=()=>({rows:[current],the_screens_own_name:'All servers',the_subject_kind:'server row',menus:[]});
window.__TAURI__.core.invoke=(command)=>Promise.resolve({
 the_all_servers_screen:answer(),the_add_dialog:add,the_keys_a_dialog_offers:{keys:[]},the_ssh_keys_screen:none,
}[command]??null);
const view=document.createElement('div'); view.id='serversview'; main.append(view);
window.__sizeTestPlace='servers';
screen('servers').itIsDrawn(view);
const tick=async()=>{await Promise.resolve(); await Promise.resolve(); await Promise.resolve();};
await tick();
const get=selector=>view.querySelector(selector);
const r=get('.svrow'), label=get('.svrow-name'), gpu=get('.svcards'), last=get('.svhw .sub');
check(label.title===name&&gpu.title===cards,'shortened names have no full title');
// From 2026-12-17 (UI review O-1 and W-3) last seen may go under the GPUs, and
// its moment under last seen, each piece kept whole; the name and GPUs keep
// one line.
for(const cell of [label,gpu,...last.children]) check(getComputedStyle(cell).whiteSpace==='nowrap','a cell can wrap');
check(!last.querySelector('.mono'),'last seen uses the fixed-width font');
const button=()=>get('.svacts .cbtn');
const btnAt=box(button()),rowAt=box(r);
checkConnectCentre(button(),'Connect');
for (const [word,act,hover] of [['Connected','disconnect','Disconnect'],['Reconnecting…','disconnect','Disconnect'],['Connect and set up','connect-and-set-up']]) {
  current=row(word,act,hover);
  screen('servers').itIsCurrentNow();
  await tick();
  sameButtonBox(button(),btnAt,word);
  still(box(get('.svrow')),rowAt,word+' row');
  checkConnectCentre(button(),word);
  if (hover) {
    button().dispatchEvent(new Event('mouseenter'));
    checkConnectCentre(button(),hover);
    sameButtonBox(button(),btnAt,hover);
    button().dispatchEvent(new Event('mouseleave'));
  }
}
const rail=shell.querySelector('.rail');
rail.innerHTML='<button>Queue</button>';
let left=false;
rail.firstElementChild.addEventListener('click',()=>{left=true;});
const atRail=box(rail.firstElementChild);
const point=[atRail.left+4,atRail.top+4];
const form=()=>view.querySelector('.sv-form-overlay .svserver-form');
const windowBox=()=>{
  const overlay=form().closest('.modal'), bounds=box(overlay), panel=box(form());
  check(bounds.left===0&&bounds.top===0&&bounds.right===innerWidth&&bounds.bottom===innerHeight,'box does not cover the window');
  // Centred across the window; from 2026-12-17 (UI review M-2) it hangs from
  // the boxes' fixed top rather than the window's middle, so a warning that
  // comes grows only its bottom.
  check(Math.abs(panel.left+panel.width/2-innerWidth/2)<1&&Math.abs(panel.top-parseFloat(getComputedStyle(overlay).paddingTop))<1,'box is not centred across the window at the boxes\' top');
  check(document.elementFromPoint(...point)===overlay,'sidebar is reachable through the box');
  overlay.dispatchEvent(new MouseEvent('click',{bubbles:true,clientX:point[0],clientY:point[1]}));
  check(!left&&form()?.isConnected,'a sidebar press dismissed the box');
};
document.dispatchEvent(new CustomEvent('servers:add-requested'));
await tick();
const hostInput=form().querySelector('input');
hostInput.value='render.example.test';
windowBox();
check(hostInput.value==='render.example.test','the typed Host was lost');
const hint=getComputedStyle(hostInput,'::placeholder').fontFamily;
check(hint===getComputedStyle(form()).fontFamily,'the hint uses a different font');
const note=form().querySelector('.swnote'), addButton=form().querySelector('button[type="submit"]');
check(getComputedStyle(note).visibility==='hidden','a free colour shows the used note');
const beforeAdd=box(addButton);
form().querySelector('.sw.b1').click();
check(getComputedStyle(note).visibility==='visible'&&note.textContent==='Already used by another server.','the used colour has no note');
still(box(addButton),beforeAdd,'Add after selecting a used colour');
form().querySelector('.sw.b2').click();
check(getComputedStyle(note).visibility==='hidden','selecting a free colour leaves the note up');
still(box(addButton),beforeAdd,'Add after selecting a free colour');
form().querySelector('.quiet').click();
servers.theEditDialogIsDrawn('s1',{...add,heading:wordsOf('Edit',[name]),the_name:name,the_host:'render.example.test',
 the_port:'22',the_standard_port:'22',the_username:'root',the_key_identifier:'',
 the_key_shows_as:'Choose a key…',fallback_folder:'Fallback folder',the_fallback_folder:'',
 fallback_picker:{choose:'Choose…',can_browse:false,unavailable:'Connect to browse'},
 connect_on_launch:'Connect on launch',save:'Save'});
windowBox();
const heading=form().querySelector('h3');
check(heading.textContent==='Edit '+name&&!heading.querySelector('.mono'),'the Edit name is not drawn in the normal font');
"#).replace("MARKS", marks);
        draw_keeping("Dec-16-All servers and forms", window, &[], &page);
    }
}

#[test]
fn december_16_settings_and_report_fit_without_cutting_the_text_field() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{APPEARANCE_SAID}{}", r#"
import * as settings from './settings.js';
import './the-return-key.js';
import './reporting.js';
const view=document.createElement('div'); view.id='stgview'; main.append(view);
screen('settings').itIsDrawn(view);
tell('settings:the-screen',said(location.hash.slice(1)));
const label=view.querySelector('button[data-stg="s-no"]');
const range=document.createRange(); range.selectNodeContents(label);
// The UI review of 2026-12-17, UI_O6: the name is never cut, so it needs no
// hover to be read in full (it ended in … with its whole name on hover).
check(getComputedStyle(label).whiteSpace==='nowrap'&&range.getBoundingClientRect().width<=label.clientWidth-parseFloat(getComputedStyle(label).paddingLeft)-parseFloat(getComputedStyle(label).paddingRight)+0.5,'Settings label can wrap or is cut');
check(new Set([...range.getClientRects()].map(r=>Math.round(r.top))).size===1,'Settings label wraps');
tell('telegram:the-walkthrough',{stage:'replied',theBotReplied:'The bot replied.',telegramIsSetUp:'Telegram is set up.',
 connectedTo:'Connected to',theChat:'Alex',done:'Done'});
const telegram=document.querySelector('#stgbotok');
const chat=[...telegram.querySelectorAll('span')].find(el=>el.textContent==='Alex');
check(chat&&getComputedStyle(chat).fontFamily===getComputedStyle(chat.parentElement).fontFamily,'the chat name uses a different font');
telegram.hidden=true;
const report={opening:'1',heading:'Report a problem',whatWentWrong:'What went wrong?',save:'Save report',cancel:'Cancel'};
tell('reporting:the-report-box',report);
const field=document.getElementById('rpsay'), panel=field.closest('.mbox'), initial=box(field);
check(field.tagName==='TEXTAREA'&&field.rows===3,'the report does not start with three lines');
const enter=new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true});
field.focus();
check(field.dispatchEvent(enter)&&document.activeElement===field,'Return does not stay in the report field');
field.value='The render stopped.\n'+('A different frame is missing.\n'.repeat(18));
field.dispatchEvent(new Event('input',{bubbles:true}));
check(box(field).height>initial.height+100&&whole(field),'the report field did not grow within its width');
// The first reading can fit in a tall window. Add enough lines to overflow every window.
field.value+=('A different frame is missing.\n'.repeat(48));
field.dispatchEvent(new Event('input',{bubbles:true}));
check(box(panel).bottom<=innerHeight,'the long report box runs below the window');
panel.scrollTop=panel.scrollHeight;
check(panel.scrollHeight>panel.clientHeight,'the long report cannot scroll within its box');
check(panel.scrollTop>0&&box(panel.querySelector('#rpsave')).bottom<=box(panel).bottom,'scrolling does not reach Save report');
tell('reporting:the-report-box',report);
check(field.value.includes('\n')&&box(field).height>initial.height,'redrawing the report lost the text or its room');
tell('reporting:the-report-box',{...report,opening:'2'});
check(!field.value&&Math.abs(box(field).height-initial.height)<0.5,'a new report did not reset the field');
"#).replace("MARKS", marks);
        draw_keeping("Dec-16-Settings Telegram and report", window, &["settings.js"], &page);
    }
}

#[test]
fn december_16_about_and_update_links_start_with_the_text() {
    for (window, marks) in STEADY_WINDOWS {
        let page = format!("{STEADY_SHELL}{}", r#"
import './menus.js';
const leftOfText=(node)=>{
  const range=document.createRange(); range.selectNodeContents(node);
  return range.getBoundingClientRect().left;
};
tell('menus:abouts-reading',{openAfterInstallFailure:true,heading:'About Smoozy',copyright:'Smoozy',
 freeSoftware:'Free and open source.',licence:'Licence',thirdParty:'Third-party licences',sourceCode:'Source code',close:'Close'});
const about=document.querySelector('.about .mbox');
const link=about.querySelector('.ab-links button');
check(Math.abs(leftOfText(link)-leftOfText(about.querySelector('.ab-notice')))<1,'About link text is inset');
about.querySelector('.mact button').click();
tell('menus:update-box',{beforeVersion:'Install',version:'0.4.5',afterVersion:'?',whatsNew:'What’s new',
 restarts:'Smoozy restarts.',skip:'Skip',install:'Install'});
const update=document.querySelector('.update-box .mbox');
check(Math.abs(leftOfText(update.querySelector('.upd-new'))-leftOfText(update.querySelector('h3')))<1,'update link text is inset');
"#).replace("MARKS", marks);
        draw_keeping("Dec-16-About and update", window, &[], &page);
    }
}

// ── All servers, keys and server boxes consistent, 2026-12-17 ─────────────
//
// The UI review of 2026-12-17 (`Audits/Build/UI review, 2026-12-17 — Astra/`).
// Each fix is checked against what is on screen with it: the Connect controls
// against Add server and Locate…, a server's ⋯ menu against a key's, Add a
// server against New key and key Details, the server page's control against
// the list's.

const DEC_17_WINDOWS: [((u32, u32), &str); 6] = [
    ((1920, 1080), ""),
    ((1280, 800), ""),
    ((901, 600), "s1 s2"),
    ((900, 600), "s1 s2 s3"),
    ((781, 600), "s1 s2 s3"),
    ((740, 560), "s1 s2 s3 s4"),
];

/// **All servers as `web/servers.js` and `web/keys.js` draw it**, from stand-in
/// answers shaped as `src/surface/servers.rs` and `src/surface/keys.rs` send
/// them: a live server, two offline ones with *last seen*, a usable key and two
/// unusable ones. The lists fold where they are 806 pixels or narrower, as
/// `web/panes.js` marks them.
const ALL_SERVERS_17: &str = r#"
import * as servers from './servers.js';
import './the-tab-key.js';
const wordsOf=(lead,values=[])=>({lead,values});
const NOW=Math.floor(Date.now()/1000);
const details=[{label:'Rename…',act:'rename'},{label:'Edit…',act:'edit'},{label:'Copy address',act:'copy-address'}];
const menus=[
 {which:'connected',the_connection:{label:'Disconnect',act:'disconnect'},going_in:[{label:'Browse files',act:'browse'},{label:'Set up',act:'set-up'}],about_itself:[],the_details:details,removing:{label:'Remove',act:'remove'}},
 {which:'disconnected',the_connection:{label:'Connect',act:'connect'},going_in:[{label:'Browse files',act:'browse',unavailable:true},{label:'Set up',act:'set-up',unavailable:true}],about_itself:[],the_details:details,removing:{label:'Remove',act:'remove'}},
];
const aServer=(id,name,badge,conn,hardware,work)=>({server:id,name,badge,the_work:[work||wordsOf('Idle')],the_hardware:hardware,the_connection:conn,the_menu:conn.act==='disconnect'?'connected':'disconnected',more:'More'});
const seen=(cards,at)=>({state:'last-seen',cards:true,in_the_list:wordsOf(cards),last_seen:wordsOf('last seen',[String(at)])});
const serverRows=[
 aServer('s1','Night box','b1',{label:'Connected',act:'disconnect',on_hover:'Disconnect'},{state:'live',cards:true,in_the_list:wordsOf('8 × RTX PRO 6000')},wordsOf('Rendering',['kitchen_final'])),
 aServer('s2','Overnight box','b2',{label:'Connect',act:'connect'},seen('2 × RTX 4090',NOW-86400*30)),
 aServer('s3','Old 4080','b4',{label:'Connect and set up',act:'connect-and-set-up'},seen('1 × RTX 4080 Super',NOW-86400*40)),
];
const addWords={heading:'Add a server',host:'Host',host_placeholder:'Host, or paste the SSH command',port:'Port',
 username:'Username',username_placeholder:'root or ubuntu',key:'Key',name:'Name',optional:'optional',
 new_key:'New key…',colour:'Colour',the_port_starts_at:'22',the_eight:['b1','b2','b3','b4','b5','b6','b7','b8'],already_used:['b1','b2','b4'],
 picked_for_you:'b3',the_swatch_note:'Already used by another server.',choose_a_key:'Choose a key…',
 get_ready:'Get the server ready to render',install_blender:'Install the latest stable Blender',
 ticking_either:'Either option connects immediately.',cancel:'Cancel',add:'Add',add_and_set_up:'Add and set up',
 validation_words:['Host is required.','Port must be 1–65535.','Username is required.','Key is required.','Choose a usable key.']};
const keyOffers={keys:Array.from({length:16},(_,i)=>({key:'p'+i,shows_as:'Provider key '+(i+1),fingerprint_start:'SHA256:ab'+i})),checking:'Checking…',open_keys:'Open SSH keys…',the_fingerprint_runs_on:'…'};
let keysAsk=null;
window.__TAURI__.core.invoke=(command,args)=>{
 if(command==='the_keys_screen'){keysAsk=args.ask;return Promise.resolve(null);}
 return Promise.resolve({the_all_servers_screen:{rows:serverRows,the_screens_own_name:'All servers',the_subject_kind:'server row',menus},the_add_dialog:addWords,the_keys_a_dialog_offers:keyOffers}[command]??null);
};
const view=document.createElement('div'); view.id='serversview'; main.append(view);
window.__sizeTestPlace='servers';
screen('servers').itIsDrawn(view);
const catalogue=view.querySelector('.sv-catalogue');
if (box(catalogue).width<=806) catalogue.dataset.narrow='folded';
const tick=async()=>{for(let i=0;i<6;i++) await Promise.resolve();};
await tick();
screen('servers').itIsCurrentNow();
await tick();
const keyRows=[
 {Identity:'k0',Name:'Studio',Fingerprint:'SHA256:o1P3H2DkqYt4',Path:'/Users/me/.ssh/studio',UsedByCount:'1',UsedByCountSaid:'1 server',verdict:'usable'},
 {Identity:'k1',Name:'Backup key',Fingerprint:'SHA256:pfr5Zgxb1111',Path:'/Users/me/.ssh/backup',UsedByCount:'0',verdict:'unusable',whatIsWrong:'File not found.'},
 {Identity:'k2',Name:'Spare key',Fingerprint:'SHA256:XBQQtJA92222',Path:'/Users/me/.ssh/spare',UsedByCount:'0',verdict:'unusable',whatIsWrong:'Permissions too open.',andWhatToDo:'Make the file readable only by you.'},
];
const keysSaid={ask:keysAsk,sshKeysHeading:'SSH keys',chooseAKey:'Add existing key…',newKey:'New key…',noSshKeysYet:'No SSH keys yet',
 whatGoesToAProvider:'Copy a public key and paste it at your provider.',notUsedYet:'Not used yet',addServerWithKey:'Add server',
 chooseItsNewLocation:'Locate…',copyPublicKey:'Copy public key',moreKeyActions:'More actions',keyDetails:'Details',closeKeyDetails:'Close',
 chooseAReplacement:'Choose a replacement…',whatAReplacementCosts:'A replacement is a different key: the saved passphrase is cleared, and every server using this key needs a new key.',
 keyScope:'Only keys you create or add here are available to Smoozy.',
 remove:'Remove from Smoozy',removeOnHover:'The key files stay on your computer.',rowCount:String(keyRows.length)};
keyRows.forEach((one,at)=>{for(const [field,said] of Object.entries(one)) if(!['verdict','whatIsWrong','andWhatToDo'].includes(field)) keysSaid['row'+at+field]=said;});
tell('keys:the-screen',keysSaid);
for (const one of keyRows) tell('keys:a-verdict',{ask:keysAsk,row:one.Identity,verdict:one.verdict,thePublicHalfIsBesideIt:one.verdict==='usable'?'yes':'no',...(one.whatIsWrong?{whatIsWrong:one.whatIsWrong}:{}),...(one.andWhatToDo?{andWhatToDo:one.andWhatToDo}:{})});
await tick();
const style=(e)=>getComputedStyle(e);
const textBox=(e)=>{const range=document.createRange();range.selectNodeContents(e);return range.getBoundingClientRect();};
const shown=(e)=>e&&!e.hidden&&e.getClientRects().length>0;
"#;

/// **A key stops naming a server the moment the server is gone** (the
/// Creator's report, 2026-12-22): the count beside each key is read again when
/// a server is removed, added or given another key, from either answer shape.
#[test]
fn a_keys_server_count_follows_the_saved_servers() {
    let page = format!("{STEADY_SHELL}{ALL_SERVERS_17}{}", r#"
const count=()=>view.querySelector('.ky-line[data-row="k0"] .ky-count').textContent;
check(count()==='1 server','the key does not start with its server: '+count());
const follows=async(why,answer,said,now)=>{
  const before=keysAsk;
  tell('servers:the-answer',answer); await tick();
  check(keysAsk!==before,why+': the SSH keys list was not read again');
  tell('keys:the-screen',{...keysSaid,ask:keysAsk,...said}); await tick();
  check(count()===now,why+': the key reads '+count());
};
const none={row0UsedByCount:'0',row0UsedByCountSaid:''}, one={row0UsedByCount:'1',row0UsedByCountSaid:'1 server'};
await follows('a removal',{what:'it-was-saved'},none,'Not used yet');
await follows('an add',{what:'it-was-saved-and-nothing-started',addRequest:'9'},one,'1 server');
await follows('a key change',{what:'it-was-saved',onlyKey:'yes'},none,'Not used yet');
await follows('a server already gone',{what:'the-server-is-gone',said:'Gone'},one,'1 server');
// The act that failed is said, under the list and above the keys.
const notice=view.querySelector('.svnotyet');
check(shown(notice)&&notice.textContent==='Gone','the act that failed is not said');
check(notice&&box(notice).top>=box(view.querySelector('.svlist')).bottom-0.5&&box(notice).bottom<=box(view.querySelector('.ky-section')).top+0.5,'the notice is not between the servers and the keys');
const before=keysAsk;
tell('servers:the-answer',{what:'the-port-will-not-do',thePortWillNotDo:'Port must be 1–65535.'}); await tick();
check(keysAsk===before,'a refused save read the SSH keys list again');
"#);
    draw("KEY-COUNT", (1280, 800), &page);
}

#[test]
fn december_17_all_servers_and_keys_read_as_one_screen() {
    for (window, marks) in DEC_17_WINDOWS {
        let page = format!("{STEADY_SHELL}{ALL_SERVERS_17}{}", r#"
// C-1: Connect, Add server and Locate… are one button: one column, one size,
// one type and colour, and their contents centred.
const connects=[...view.querySelectorAll('.svacts .cbtn')], adds=[...view.querySelectorAll('.ky-addcell .ky-tile-add')].filter(shown);
check(connects.length===3&&adds.length===3,'the button column holds '+connects.length+' and '+adds.length);
const first=box(adds[0]);
for (const b of [...connects,...adds]) {
  const at=box(b);
  check(Math.abs(at.left-first.left)<0.5&&Math.abs(at.width-first.width)<0.5&&Math.abs(at.height-first.height)<0.5,(b.textContent.trim())+' is not Add server\'s size: '+[at.left,at.width,at.height]+' vs '+[first.left,first.width,first.height]);
  check(style(b).fontSize===style(adds[0]).fontSize&&style(b).fontWeight===style(adds[0]).fontWeight,b.textContent.trim()+' type differs from Add server: '+style(b).fontSize+'/'+style(b).fontWeight);
  const centre=b.matches('.cbtn')?checkConnectCentre(b,b.querySelector('.cnow').textContent):middleX(textBox(b));
  check(Math.abs(centre-middleX(at))<=1,b.textContent.trim()+' is off centre');
}
const addCentres=adds.map(b=>middleX(textBox(b)));
for (const button of connects) {
  const centre=checkConnectCentre(button,button.querySelector('.cnow').textContent);
  for (const other of addCentres) check(Math.abs(centre-other)<=1,'Connect is out of line with Add server or Locate…');
}
const holder=connects[0].parentElement, original=connects[0], originalAt=box(original);
checkConnectionStates(row=>{
  const button=servers.theConnectControl(row);
  holder.querySelector('.cbtn').replaceWith(button);
  return button;
},(button,label,centre)=>{
  sameButtonBox(button,originalAt,label+' in the list');
  for (const other of addCentres) check(Math.abs(centre-other)<=1,label+' is out of line with Add server or Locate…');
},'s1');
holder.querySelector('.cbtn').replaceWith(original);
check(style(connects[1]).color===style(adds[0]).color,'an idle Connect is '+style(connects[1]).color+', Add server '+style(adds[0]).color);
const liveOne=connects[0], liveAt=box(liveOne);
liveOne.dispatchEvent(new Event('mouseenter'));
checkConnectCentre(liveOne,'Disconnect');
sameButtonBox(liveOne,liveAt,'Disconnect');
liveOne.dispatchEvent(new Event('mouseleave'));
// P-1: a focused Disconnect stays Disconnect after the pointer passes over it.
liveOne.focus();
liveOne.dispatchEvent(new Event('mouseenter')); liveOne.dispatchEvent(new Event('mouseleave'));
check(liveOne.querySelector('.cnow').textContent==='Disconnect'&&liveOne.classList.contains('cstop'),'a focused control went back to '+liveOne.querySelector('.cnow').textContent);
checkConnectCentre(liveOne,'Disconnect');
sameButtonBox(liveOne,liveAt,'focused Disconnect');
liveOne.blur();
check(liveOne.querySelector('.cnow').textContent==='Connected'&&!liveOne.classList.contains('cstop'),'the control did not come back to Connected');
// P-3: an unusable key's name reads as a usable one's; Not used yet is the
// grey of the muted words beside it, at full strength.
const names=[...view.querySelectorAll('.ky-line .ky-name')];
for (const n of names) check(style(n).opacity==='1'&&style(n).color===style(names[0]).color,'the key name '+n.textContent+' is faded: '+style(n).opacity);
const unused=[...view.querySelectorAll('.ky-line .ky-count')].filter(c=>c.textContent==='Not used yet');
const grey=style(view.querySelector('.svhw.stale')).color;
for (const c of unused) check(style(c).opacity==='1'&&style(c).color===grey,'Not used yet is '+style(c).color+' at '+style(c).opacity+', the muted words '+grey);
// O-1 and W-3: an offline row's GPUs take the room first; last seen follows
// after a spaced dot or goes under them, and is never cut.
for (const r of [...view.querySelectorAll('.svrow')].slice(1)) {
  const hw=r.querySelector('.svhw'), cards=hw.querySelector('.svcards'), sub=hw.querySelector('.sub');
  const room=box(hw).width;
  check(cards.scrollWidth<=cards.clientWidth+1||box(cards).width>=room-0.5,'the GPUs give way to last seen: '+box(cards).width+' of '+room);
  const sameLine=Math.abs(box(sub).top-box(cards).top)<4;
  if (sameLine) check(box(sub).left-box(cards).right>=8,'no room around the dot: '+(box(sub).left-box(cards).right).toFixed(1));
  else check(box(sub).top>=box(cards).bottom-1,'last seen overlaps the GPUs');
  for (const piece of sub.querySelectorAll('span')) check(box(piece).right<=box(hw).right+0.5&&piece.scrollWidth<=piece.clientWidth+1,'last seen is cut: '+piece.textContent);
  check(hw.title.includes(' · '),'the row\'s hover text has no dot: '+hw.title);
}
// C-2 and B-3: a server's ⋯ and a key's ⋯ are one size and open one menu.
const serverMore=view.querySelector('.svrow .svmore'), keyMore=view.querySelector('.ky-line .ky-more'), keySummary=keyMore.querySelector('summary');
check(Math.abs(box(serverMore).width-box(keySummary).width)<0.5&&Math.abs(box(serverMore).height-box(keySummary).height)<0.5,'the two ⋯ differ: '+[box(serverMore).width,box(serverMore).height]+' vs '+[box(keySummary).width,box(keySummary).height]);
serverMore.click(); await tick();
const serverMenu=document.querySelector('.svctx:not(.ky-plusmenu)');
const look=(menu,opener)=>{const items=[...menu.querySelectorAll('button')].filter(shown);const one=items[0];
  return {width:Math.round(box(menu).width),padding:style(menu).padding,radius:style(menu).borderRadius,height:Math.round(box(one).height*10)/10,size:style(one).fontSize,weight:style(one).fontWeight,inset:style(one).padding,border:style(one).borderTopWidth,gap:Math.round((box(opener).left-box(menu).right)*2)/2,top:Math.round(box(menu).top-box(opener).top),rules:menu.querySelectorAll('hr').length>0};};
const serverLook=look(serverMenu,serverMore);
check(style(serverMenu.querySelector('button.dg')).color!==style(serverMenu.querySelector('button')).color,'server removal lost its warning colour');
check(document.activeElement===serverMenu.querySelector('button'),'the server menu does not start on its first item');
// W-2: a resized window closes the menu and hands the focus back.
window.dispatchEvent(new Event('resize'));
check(!document.querySelector('.svctx')&&document.activeElement===serverMore,'the server menu stays open after a resize');
keySummary.click(); await new Promise(done=>setTimeout(done,30));
const keyMenu=keyMore.querySelector('.ky-tile-menu');
check(keyMore.open&&document.activeElement===keyMenu.querySelector('button'),'the key menu does not start on its first item');
const keyLook=look(keyMenu,keySummary);
check(JSON.stringify(serverLook)===JSON.stringify(keyLook),'the two menus differ: '+JSON.stringify(serverLook)+' vs '+JSON.stringify(keyLook));
check(keyLook.gap>=3&&keyLook.gap<=4.5,'the menu stands '+keyLook.gap+' from its ⋯');
// F-1: Tab from the key menu closes it and goes back to its ⋯.
const last=[...keyMenu.querySelectorAll('button')].filter(shown).pop();
check(last.previousElementSibling.matches('hr')&&last.textContent===keysSaid.remove&&last.title===keysSaid.removeOnHover,'missing removal action or tooltip after the divider');
check(style(last).color===style(keyMenu.querySelector('button')).color,'key removal is not in normal text');
last.focus();
const tabbed=new KeyboardEvent('keydown',{key:'Tab',bubbles:true,cancelable:true});
last.dispatchEvent(tabbed);
if (!tabbed.defaultPrevented) window.dispatchEvent(tabbed);
check(!keyMore.open&&document.activeElement===keySummary,'Tab left the key menu open or went to '+(document.activeElement.textContent||document.activeElement.className));
keySummary.click(); await new Promise(done=>setTimeout(done,30));
window.dispatchEvent(new Event('resize'));
check(!keyMore.open&&document.activeElement===keySummary,'the key menu stays open after a resize');
// An unusable key's menu, with its replacement and the sentence before it,
// holds only its rows: no row is taller than its words.
const goneMore=[...view.querySelectorAll('.ky-line .ky-more')].pop();
goneMore.querySelector('summary').click(); await new Promise(done=>setTimeout(done,30));
for (const piece of [...goneMore.querySelector('.ky-tile-menu').children].filter(shown)) {
  if (piece.tagName==='HR') continue;
  check(box(piece).height<=textBox(piece).height+16.5,'a key menu row is '+box(piece).height+' high for '+textBox(piece).height+' of words: '+piece.textContent.slice(0,30));
}
goneMore.open=false;
// D-1: the SSH keys + near the window's foot opens its menu over itself,
// never on it.
const plus=view.querySelector('.ky-section .as-plus');
const room=document.createElement('div'); room.style.height='2000px'; catalogue.prepend(room);
let scroller=plus.parentElement; while (scroller&&!(['auto','scroll'].includes(style(scroller).overflowY)&&scroller.scrollHeight>scroller.clientHeight)) scroller=scroller.parentElement;
check(!!scroller,'nothing scrolls the SSH keys heading');
if (scroller) scroller.scrollTop+=box(plus).bottom-(innerHeight-30);
await tick();
const plusAt=box(plus);
plus.click(); await tick();
const plusMenu=document.querySelector('.ky-plusmenu');
check(!!plusMenu,'the + opened no menu');
if (plusMenu) {
  const menuAt=box(plusMenu);
  check(menuAt.bottom<=plusAt.top-3||menuAt.top>=plusAt.bottom+3,'the + menu covers its +: '+[menuAt.top,menuAt.bottom]+' vs '+[plusAt.top,plusAt.bottom]);
  check(document.elementFromPoint(plusAt.left+plusAt.width/2,plusAt.top+plusAt.height/2)===plus,'the + is under its menu');
  check(menuAt.top>=8&&menuAt.bottom<=innerHeight-8,'the + menu leaves the window');
}
room.remove();
if (takingPictures) {
  scroller.scrollTop=0;
  plus.click(); await tick();
  liveOne.replaceWith(servers.theConnectControl({server:'s1',the_connection:connectionStates[0]}));
}
"#).replace("MARKS", marks);
        draw_keeping("Dec-18-All servers and keys", window, &[], &page);
    }
}

#[test]
fn december_17_server_and_key_boxes_are_one_kind() {
    for (window, marks) in DEC_17_WINDOWS {
        let page = format!("{STEADY_SHELL}{APPEARANCE_SAID}{ALL_SERVERS_17}{}", r#"
import './settings.js';
import './the-return-key.js';
import './reporting.js';
const open=()=>[...document.querySelectorAll('.modal')].filter(m=>!m.hidden&&box(m).width>0).pop();
const coversAll=(m,what)=>{const at=box(m);check(at.left===0&&at.top===0&&at.right===innerWidth&&at.bottom===innerHeight,what+' does not shade the whole window: '+[at.left,at.top,at.right,at.bottom]);};
// Add a server.
document.dispatchEvent(new CustomEvent('servers:add-requested'));
await tick();
let modal=open(); const form=modal.querySelector('.svserver-form');
coversAll(modal,'Add a server');
const addAt=box(form);
const hostField=form.querySelector('input'), addButton=form.querySelector('button[type="submit"]');
// A-1: Colour sits level with its swatches.
const colour=[...form.querySelectorAll('.frm > label')].find(l=>l.textContent==='Colour'), swatches=form.querySelector('.swatches');
check(Math.abs((box(colour).top+box(colour).bottom)/2-(box(swatches).top+box(swatches).bottom)/2)<1,'Colour sits '+((box(colour).top+box(colour).bottom)/2-(box(swatches).top+box(swatches).bottom)/2).toFixed(1)+' off its swatches');
// M-2 and O-2: the duplicate warning moves nothing above it, and Add stays in view.
const hostAt=box(hostField), formTop=box(form).top;
tell('servers:the-answer',{what:'the-add-was-checked',mayAlreadyHave:'You may already have this server.',mayAlreadyHaveNamed:'Night box',mayAlreadyHaveRest:'has the same host and port. It may be a different server.'});
tell('servers:the-answer',{what:'the-add-was-checked',mayAlreadyHave:'You may already have this server.',mayAlreadyHaveNamed:'Night box',mayAlreadyHaveRest:'has the same host and port. It may be a different server.',alreadyCalled:'Another server is already called',alreadyCalledNamed:'Night box',alreadyCalledRest:'In the sidebar, only the badge tells them apart.'});
await tick();
check(form.querySelectorAll('.mwarn:not([hidden])').length===2,'the warnings did not come');
still(box(hostField),hostAt,'Host under the warnings');
check(Math.abs(box(form).top-formTop)<0.5,'the box moved up as it grew');
const addNow=box(addButton);
check(addNow.bottom<=box(form).bottom-8&&addNow.top>=box(form).top,'Add is outside its box: '+[addNow.top,addNow.bottom]+' in '+[box(form).top,box(form).bottom]);
check(document.elementFromPoint(addNow.left+addNow.width/2,addNow.top+addNow.height/2)===addButton,'Add is covered');
check(box(form).bottom<=innerHeight,'the box runs out of the window');
// B-1: the key list stops 8 pixels above the box's foot.
form.scrollTop=0; await tick();
const face=form.querySelector('.pick > button');
face.dispatchEvent(new MouseEvent('click',{bubbles:true,detail:1}));
await tick();
const keyList=form.querySelector('.pick .ddl');
check(shown(keyList),'the key list did not open');
if (shown(keyList)) check(box(form).bottom-box(keyList).bottom>=7.5&&box(keyList).top-box(face).bottom>=3.5,'the key list stands '+(box(form).bottom-box(keyList).bottom).toFixed(1)+' from the box\'s foot');
const addRight=box(addButton).right;
form.querySelector('.btn.quiet').click(); await tick();
// C-3: New key and key Details sit and close as Add a server does.
const plus=view.querySelector('.ky-section .as-plus'); plus.click(); await tick();
document.querySelector('.ky-plusmenu button').click(); await tick();
modal=open(); let panel=modal.querySelector('.mbox');
coversAll(modal,'New key');
check(Math.abs(box(panel).left-addAt.left)<0.5&&Math.abs(box(panel).top-addAt.top)<0.5&&Math.abs(box(panel).width-addAt.width)<0.5,'New key sits apart from Add a server: '+[box(panel).left,box(panel).top]+' vs '+[addAt.left,addAt.top]);
modal.hidden=true;
const more=view.querySelector('.ky-line .ky-more'); more.querySelector('summary').click(); await new Promise(done=>setTimeout(done,30));
more.querySelector('.ky-tile-menu button').click(); await tick();
modal=open(); panel=modal.querySelector('.mbox');
coversAll(modal,'Details');
check(Math.abs(box(panel).left-addAt.left)<0.5&&Math.abs(box(panel).top-addAt.top)<0.5,'Details sits apart from Add a server');
const close=[...panel.querySelectorAll('button')].filter(shown).pop();
check(close.textContent==='Close'&&Math.abs(box(close).right-addRight)<0.5,'Close is not at the right where Add ends: '+box(close).right+' vs '+addRight);
modal.hidden=true;
// C-6: the Edit box's Choose… is the small button the other folder fields use.
servers.theEditDialogIsDrawn('s1',{...addWords,heading:wordsOf('Edit',['Night box']),the_name:'Night box',the_host:'render.example.test',
 the_port:'22',the_standard_port:'22',the_username:'root',the_key_identifier:'',the_key_shows_as:'Choose a key…',
 fallback_folder:'Fallback folder',the_fallback_folder:'',the_fallback_placeholder:'Smoozy’s folder',the_fallback_note:'Where jobs go when their output folder can’t be used here.',
 fallback_picker:{choose:'Choose…',can_browse:false,unavailable:'Connect to browse folders.',changed:'Save connection changes to browse folders.'},
 connect_on_launch:'Connect on launch',save:'Save'});
await tick();
modal=open();
coversAll(modal,'Edit');
const choose=modal.querySelector('.svfallback-field button');
// Settings' download folder and Report a problem's Save in, as their own
// modules draw them.
const settingsView=document.createElement('div'); settingsView.id='stgview'; main.append(settingsView);
screen('settings').itIsDrawn(settingsView);
tell('settings:the-screen',{...said('light'),choose:'Choose…',downloadFolder:'/Users/me/Renders'});
tell('reporting:the-report-box',{opening:'1',heading:'Report a problem',whatWentWrong:'What went wrong?',choose:'Choose…',save:'Save report',cancel:'Cancel'});
const settingsChoose=settingsView.querySelector('.stgrow .mini'), reportChoose=document.getElementById('rpchoose');
check(shown(settingsChoose)&&shown(reportChoose)&&settingsChoose.textContent==='Choose…'&&reportChoose.textContent==='Choose…','the other folder fields\' Choose… are not drawn');
for (const other of [settingsChoose,reportChoose]) {
  check(Math.abs(box(choose).width-box(other).width)<0.5&&Math.abs(box(choose).height-box(other).height)<0.5&&style(choose).fontSize===style(other).fontSize&&style(choose).fontWeight===style(other).fontWeight,'the Edit box\'s Choose… is '+[box(choose).width,box(choose).height,style(choose).fontSize]+', the other folder fields\' '+[box(other).width,box(other).height,style(other).fontSize]);
}
"#).replace("MARKS", marks);
        draw_keeping("Dec-17-Server and key boxes", window, &["settings.js"], &page);
    }
}

#[test]
fn december_17_a_servers_page_control_is_the_lists_button() {
    for (window, marks) in DEC_17_WINDOWS {
        let page = format!("{STEADY_SHELL}{ALL_SERVERS_17}{}", r#"
// M-1: the server page's control keeps the list's width and look in every
// state, so the name and address beside it never move.
const listButton=view.querySelector('.svacts .cbtn');
const listAt=box(listButton), listStyle=style(listButton);
view.style.display='none';
const head=document.createElement('div'); head.className='mhead'; main.append(head);
head.innerHTML='<div class="mtop"><h1><span class="badge b1"></span><span>Render box A with a much longer name than anyone expects</span></h1><span class="addr mono selectable">root@ssh-4c8e1f0a9b2d.very-long-provider-hostname.example.com:22042</span><span class="mconnection"></span></div><div class="hw"><span>4 × RTX 4090</span></div>';
const holder=head.querySelector('.mconnection'), name=head.querySelector('h1'), address=head.querySelector('.addr');
const mount=row=>{
  const b=servers.theConnectControl(row);
  holder.replaceChildren(b);
  return b;
};
const idle=mount({server:'s9',the_connection:connectionStates[0]});
const nameAt=box(name), addressAt=box(address), buttonAt=box(idle);
checkConnectionStates(mount,(b,label)=>{
  const at=box(b);
  check(Math.abs(at.width-listAt.width)<0.5&&Math.abs(at.height-listAt.height)<0.5,label+' on the page is '+[at.width,at.height]+', the list is '+[listAt.width,listAt.height]);
  check(style(b).fontSize===listStyle.fontSize&&style(b).fontWeight===listStyle.fontWeight&&style(b).justifyContent===listStyle.justifyContent,label+' on the page is drawn differently from the list');
  still(box(name),nameAt,label+' name'); still(box(address),addressAt,label+' address');
  sameButtonBox(b,buttonAt,label+' on the page');
},'s9');
holder.replaceChildren(idle);
"#).replace("MARKS", marks);
        draw_keeping("Dec-18-Server page control", window, &[], &page);
    }
}

#[test]
fn december_17_queue_and_history_keep_list_focus_and_room() {
    for (window, marks) in DEC_17_WINDOWS {
        let page = format!("{STEADY_SHELL}{}", r#"
import './the-queue.js';
import './the-history.js';
import './the-tab-key.js';
const queue=document.createElement('div'), history=document.createElement('div');
queue.id='queueview'; history.id='historyview';
main.append(queue,history);
screen('queue').itIsDrawn(queue);
screen('history').itIsDrawn(history);
const queueHead={theHeading:'Queue',theJobsFigure:'0',theJobsWord:'jobs',theServersFigure:'0',theServersWord:'servers'};
const historyHead={theHeading:'History',theJobsFigure:'0',theJobsWord:'jobs',keptUntilYouClearThem:'kept until you clear them'};
history.hidden=true;
tell('queue:the-queue',queueHead);
const emptyQueue=box(queue.querySelector('.qhead'));
queue.hidden=true; history.hidden=false;
tell('history:the-history',historyHead);
const emptyHistory=box(history.querySelector('.qhead'));
const historyCount=history.querySelector('.qhead .qsub');
// In a wide face the note has no room beside the title in a narrow list and
// takes the next line, so the two headers are one height only where it has.
const noteIsBeside=()=>box(historyCount).top<box(history.querySelector('h1')).bottom;
if (noteIsBeside()) {
  still(emptyHistory,emptyQueue,'empty History and Queue header');
  check(emptyHistory.height===emptyQueue.height,'the empty headers must be exactly the same height');
}
check(whole(historyCount)&&historyCount.textContent.includes(historyHead.keptUntilYouClearThem),'the empty History note was lost');
check(!history.querySelector('.hclear'),'empty History still reserves space for its clear buttons');
// The list can also be dragged down to 280 pixels in a wide window.
const bodyStyle=main.parentElement.style;
bodyStyle.setProperty('--list-w','280px');
const narrowHistory=box(history.querySelector('.qhead'));
history.hidden=true; queue.hidden=false;
const narrowQueue=box(queue.querySelector('.qhead'));
queue.hidden=true; history.hidden=false;
check(noteIsBeside()?narrowHistory.height===narrowQueue.height:whole(historyCount),'the empty headers differ at the minimum list width: '+narrowQueue.height+' → '+narrowHistory.height);
bodyStyle.removeProperty('--list-w');
const historyReading=(frames='12000')=>({...historyHead,theJobsFigure:'2',theFilter:'Filter',clearAllHistory:'Clear all history',hrowCount:'2',hrowChosen:'done',
 hrow0Job:'done',hrow0Name:'Kitchen A',hrow0Frames:frames,hrow0Of:frames,hrow0HowLong:'6h 42m',hrow0Ending:'Done',hrow0When:'1792592528',
 hrow1Job:'other',hrow1Name:'Kitchen B — long lighting setup '.repeat(5),hrow1Server:'Render box with a long name',
 hrow1Frames:'240',hrow1Of:'240',hrow1HowLong:'2h 14m',hrow1Ending:'Interrupted',hrow1When:'1792592528'});
tell('history:the-history',historyReading());
const finished=()=>history.querySelector('[data-job="done"]'), other=()=>history.querySelector('[data-job="other"]');
const name=finished().querySelector('.hn'), frames=finished().querySelector('.hnum'), status=finished().querySelector('.qst');
check(whole(name)&&whole(frames)&&whole(status),'History clipped a short job name, the status, or a large frame count');
check(Math.abs(box(frames).right-box(other().querySelector('.hnum')).right)<0.5,'frame counts differ in alignment across History rows');
const otherName=other().querySelector('.hn');
check(other().title.includes('Kitchen B — long lighting setup')&&getComputedStyle(otherName).textOverflow==='ellipsis','the long name is not readable on hover');
other().focus();
const otherWas=box(other()), finishedWas=box(finished());
tell('history:the-history',historyReading());
check(document.activeElement===other()&&finished().getAttribute('aria-current')==='true','a History refresh changed focus or selection');
still(box(other()),otherWas,'focused History job'); still(box(finished()),finishedWas,'selected History neighbour');
check(history.querySelector('.hclear button').textContent==='Clear all history','History with jobs has lost its clear button');
history.hidden=true; queue.hidden=false;
const queueReading=(state='Waiting',paused=false)=>({...queueHead,theJobsFigure:'2',theServersFigure:'2',lineCount:'2',rowCount:'2',
 line0Server:'first',line0Name:'Render box with a long name',line0Rendering:'1',line0Waiting:'0',line0PauseOffered:true,
 line1Server:'second',line1Name:'Backup box with another long name',line1Rendering:'0',line1Waiting:'1',line1PauseOffered:true,line1Paused:paused,
 pauseQueueTip:'Pause queue',resumeQueueWord:'Resume queue',pausedWord:'Paused',renderingWord:'rendering',waitingWord:'waiting',
 row0Job:'rendering',row0Line:'0',row0Name:'Kitchen lighting',row0State:'Rendering',entryJob:'rendering',entryName:'Kitchen lighting',
 row1Job:'waiting',row1Line:'1',row1Name:'Waiting job with a long name',row1State:state,row1Grip:true,moveToTheTop:'Move to the top of the queue'});
tell('queue:the-queue',queueReading());
const waiting=()=>queue.querySelector('[data-job="waiting"]'), selected=()=>queue.querySelector('[data-job="rendering"]');
const pause=(id)=>queue.querySelector('.qpause[data-server="'+id+'"]');
const waitingWas=box(waiting()), selectedWas=box(selected()), neighbourPause=box(pause('first'));
waiting().focus();
tell('queue:the-queue',queueReading());
check(document.activeElement===waiting()&&selected().getAttribute('aria-current')==='true','a Queue refresh changed focus or selection');
still(box(waiting()),waitingWas,'focused Queue job'); still(box(selected()),selectedWas,'selected Queue neighbour');
pause('second').focus();
const pauseWas=box(pause('second'));
tell('queue:the-queue',queueReading());
check(document.activeElement===pause('second'),'a refresh lost the second server’s Pause button');
still(box(pause('second')),pauseWas,'second server’s Pause'); still(box(pause('first')),neighbourPause,'first server’s Pause');
tell('queue:the-queue',queueReading('Waiting',true));
check(document.activeElement===pause('second')&&pause('second').getAttribute('aria-label')==='Resume queue','Pause did not retain focus when it became Resume');
const menuOn=()=>waiting().dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:innerWidth-5,clientY:innerHeight-5}));
menuOn();
const menu=document.querySelector('.queue-ctx');
check(box(menu).right<=innerWidth-7.5&&box(menu).bottom<=innerHeight-7.5,'Queue menu crossed the window gutter');
tell('queue:the-queue',queueReading('Waiting',true));
menu.querySelector('button').dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true,cancelable:true}));
check(!menu.isConnected&&document.activeElement===waiting(),'Tab lost the Queue row after the waiting refresh');
menuOn();
window.dispatchEvent(new Event('resize'));
check(!document.querySelector('.queue-ctx')&&document.activeElement===waiting(),'resizing lost focus or left a Queue menu open');
// Capture the open Queue menu, both empty headings and populated History at
// different widths after the same checks have run at every width.
if (takingPictures && innerWidth===900) {
  keepMenuForPicture();
  menuOn();
} else if (innerWidth===901) {
  tell('queue:the-queue',queueHead);
} else {
  queue.hidden=true; history.hidden=false;
  if (innerWidth===781) tell('history:the-history',historyHead);
}
"#).replace("MARKS", marks);
        draw_keeping("Dec-17-Queue and History", window, &["the-history.js"], &page);
    }
}

#[test]
fn december_17_menus_share_their_size_keys_and_window_gutter() {
    // Exercise the real commands even on macOS, where this button is normally absent.
    let mut bar = smoozy_desktop::surface::menus::the_menu_bar();
    bar.drawn_by_the_application = true;
    let bar = serde_json::to_string(&bar).unwrap();
    for (window, marks) in DEC_17_WINDOWS {
        let page = format!("{STEADY_SHELL}{ALL_SERVERS_17}{}", r#"
import * as ck from './the-dependency-check.js';
import * as appMenus from './menus.js';
import './the-queue.js';
const key=(what,shiftKey=false)=>document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:what,shiftKey,bubbles:true,cancelable:true}));
const openAtEdge=el=>el.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:innerWidth-5,clientY:innerHeight-5}));
const inside=menu=>box(menu).left>=7.5&&box(menu).top>=7.5&&box(menu).right<=innerWidth-7.5&&box(menu).bottom<=innerHeight-7.5;
const metrics=menu=>{
  const button=menu.querySelector('button:not(:disabled)');
  return [box(menu).width,box(button).width,box(button).height,style(button).fontSize,style(button).fontWeight,
    style(button).textAlign,style(button).color,style(menu).padding,style(menu).borderRadius];
};
const more=view.querySelector('.svmore');
more.click();
const serverMenu=view.querySelector('.svctx'), reference=metrics(serverMenu);
key('Tab');
check(!serverMenu.isConnected&&document.activeElement===more,'server menu failed to return focus to its dots');
openAtEdge(more.closest('.svrow'));
const serverContext=view.querySelector('.svctx');
check(inside(serverContext),'All servers right-click menu crossed the window gutter');
key('Escape');
view.hidden=true;
const checkMenu=(menu,label)=>{
  check(menu&&inside(menu),label+' menu crossed the window gutter');
  const actual=metrics(menu);
  check(actual.every((value,i)=>typeof value==='number'?Math.abs(value-reference[i])<0.5:value===reference[i]),
    label+' menu differs from All servers: '+actual+' vs '+reference);
};
const queue=document.createElement('div');queue.id='queueview';main.append(queue);
screen('queue').itIsDrawn(queue);
tell('queue:the-queue',{theHeading:'Queue',lineCount:'1',line0Server:'a',line0Name:'Render box with a long name',
 rowCount:'1',row0Job:'a',row0Line:'0',row0Name:'Waiting job with a long name',row0Grip:true,row0State:'Waiting',moveToTheTop:'Move to the top of the queue'});
const waiting=queue.querySelector('.qrow');
openAtEdge(waiting);
checkMenu(document.querySelector('.queue-ctx'),'Queue');
key('Tab',true);
check(!document.querySelector('.queue-ctx')&&document.activeElement===waiting,'Shift+Tab did not return to the Queue job');
queue.hidden=true;
const browser=document.createElement('div');browser.className='files';main.append(browser);
const folder={...row('lighting_assets_with_a_long_name'),icon:'folder',kind:'Folder',size:null};
const encode=text=>Array.from(new TextEncoder().encode(text));
const path={shown:'/work',bytes:encode('/work')};
const toolbar={upload:'Upload…',download:'Download',new_folder:'New folder',rename:'Rename',cut:'Cut',copy:'Copy',
 paste:'Paste',delete:'Delete',refresh:'Refresh',render_settings:'Render settings…',check_dependencies:'Check dependencies…',
 go_to_projects:'Go to projects',projects:{shown:'/projects',bytes:encode('/projects')},one_chosen:words('1 selected')};
const answer={folder:path,listing:{is:'rows',rows:[folder]},headers,unavailable:[],path:[{shown:'work',here:true,folder:path}],toolbar,
 bottom:{uploads_go_to:words('Uploads go to /work'),what_is_in_the_folder:words('1 folder'),show_hidden_files:{label:'Show hidden files',ticked:false}},
 menus:[{which:'folder',items:[{act:'download',label:words('Download')},{act:'download-to',label:words('Download to…')},{act:'delete',label:words('Delete'),after_a_divider:true,in_red:true}]}]};
const previous=window.__TAURI__.core.invoke;
window.__TAURI__.core.invoke=(command,args)=>command==='the_files_tab'?Promise.resolve(answer):previous(command,args);
const tab=window.__tabs.find(one=>one.tab==='files');
tab.itIsDrawn(browser);tab.itIsShowing('s1');
await tick();
const file=()=>browser.querySelector('.frow:not(.fhead)');
const tools=browser.querySelector('.ftools');
const neighbours=()=>[tools,browser.querySelector('.flist'),tools.querySelector('.goslot'),tools.querySelector('[data-file-act="refresh"]')].map(box);
const empty=neighbours();
const go=tools.querySelector('.goslot');
const inset=box(tools).left+parseFloat(style(tools).paddingLeft);
const onLine=[...tools.children].filter(el=>el.matches('button,.blendonly,.goslot')&&Math.abs(box(el).top-box(go).top)<1);
if (shell.dataset.narrow.includes('s2') && box(go).top>box(tools.firstElementChild).top+1) {
  check(Math.abs(Math.min(...onLine.map(el=>box(el).left))-inset)<0.5,'a reserved slot left a hole on the wrapped toolbar line');
}
file().click();
neighbours().forEach((at,i)=>still(at,empty[i],'selecting a folder, neighbour '+i));
check(box(browser.querySelector('.goslot')).width>0&&box(browser.querySelector('[data-file-act="refresh"]')).left>=inset,'the Files controls are outside the toolbar');
openAtEdge(file());
checkMenu(browser.querySelector('.fctx'),'Files');
key('ArrowDown');
check(document.activeElement.textContent==='Download to…','the Files arrow did not move to the next action');
key('Tab');
check(!browser.querySelector('.fctx')&&document.activeElement===file(),'Tab did not close Files menu and return to the row');
openAtEdge(file());
window.dispatchEvent(new Event('resize'));
check(!browser.querySelector('.fctx')&&document.activeElement===file(),'resizing lost focus or left a Files menu open');
browser.hidden=true;
const sheet=document.createElement('div');sheet.className='sheet';sheet.style.cssText='position:relative;width:100%;height:280px';main.append(sheet);
const body=sheet.appendChild(document.createElement('div'));
const dot=sheet.appendChild(document.createElement('button'));
dot.textContent='⋯';dot.style.cssText='position:absolute;right:12px;top:24px;width:23px;height:20px';
ck.thePanelFor('s1').shown={body};
const openDependencyMenu=()=>ck.theRowsMenuIsOpened('s1',{}, {at:0,more:'More',more_items:[{label:'Locate…',act:'locate'},{label:'Show in Files',act:'show'}]},dot);
openDependencyMenu();
const depMenu=sheet.querySelector('.ck-row-menu');
checkMenu(depMenu,'Dependency check');
check(Math.abs(box(dot).left-box(depMenu).right-4)<1,'dependency menu is not four pixels from its dots');
key('Tab');
check(!depMenu.isConnected&&document.activeElement===dot,'dependency menu did not return focus to the dots');
sheet.hidden=true;
const title=document.createElement('div');title.className='titlebar';shell.prepend(title);
shell.style.gridTemplateRows='38px minmax(0,1fr)';
title.innerHTML='<span id="app-name">Smoozy</span>';
const from=main.appendChild(document.createElement('input'));from.setAttribute('aria-label','Filter');
window.__TAURI__.core.invoke=command=>Promise.resolve(command==='the_menu_bar'?APP_MENU_COMMANDS:null);
await appMenus.theMenusAreDrawn();
const appOpener=title.querySelector('.mnu-btn');
from.focus();
appOpener.focus();
appOpener.click();
const appMenu=title.querySelector('.mb .ctx');
checkMenu(appMenu,'App');
const menuItems=list=>Array.from(list.querySelectorAll('button'),button=>button.dataset.item).join(',');
check(menuItems(appMenu)==='edit,window.full-screen,smoozy.check-for-updates,smoozy.help,smoozy.report-a-problem,smoozy.about,smoozy.quit','unexpected top-level commands');
const editButton=appMenu.querySelector('[data-item="edit"]');
const editMenu=title.querySelector('#mnu-edit');
check(editMenu.hidden&&document.activeElement===editButton,'Edit should start closed and focused');
key('ArrowRight');
checkMenu(editMenu,'Edit');
check(menuItems(editMenu)==='edit.undo,edit.redo,edit.cut,edit.copy,edit.paste,edit.select-all','unexpected Edit commands');
check(editButton.getAttribute('aria-expanded')==='true'&&document.activeElement.dataset.item==='edit.undo','Right did not enter Edit');
key('Escape');
check(editMenu.hidden&&document.activeElement===editButton&&!title.querySelector('.mb').hidden,'Escape did not return to Edit');
editButton.click();
key('ArrowLeft');
check(editMenu.hidden&&document.activeElement===editButton,'Left did not close the submenu');
from.value='Select this';
from.setSelectionRange(0,0);
editButton.click();
key('End');
key('Enter');
check(title.querySelector('.mb').hidden&&document.activeElement===from&&from.selectionStart===0&&from.selectionEnd===from.value.length,
  'Select all failed to edit the original field');
appOpener.click();
check(editMenu.hidden&&document.activeElement===editButton,'reopening the menu left Edit open');
const titleAt=box(title), mainAt=box(main);
key('End');
const last=document.activeElement;
const height=Object.getOwnPropertyDescriptor(window,'innerHeight');
Object.defineProperty(window,'innerHeight',{configurable:true,value:Math.min(165,innerHeight-80)});
window.dispatchEvent(new Event('resize'));
check(inside(appMenu)&&appMenu.scrollHeight>appMenu.clientHeight&&appMenu.scrollTop>0,'the resized app menu does not scroll within its gutter');
check(appMenu.contains(last)&&box(last).bottom<=box(appMenu).bottom+1,'the focused menu action is outside the scroll area');
still(box(title),titleAt,'title bar after resize');still(box(main),mainAt,'main area after resize');
key('Tab',true);
check(title.querySelector('.mb').hidden&&document.activeElement===from,'the app menu did not return to the preceding field');
if (height) Object.defineProperty(window,'innerHeight',height); else delete window.innerHeight;
if (takingPictures) {
  keepMenuForPicture();
  if (innerWidth===1280) {
    from.hidden=true;
    view.hidden=false;
    more.click();
  } else if (innerWidth===901) {
    from.hidden=true;
    browser.hidden=false;
    openAtEdge(file());
  } else if (innerWidth===900) {
    from.hidden=true;
    sheet.hidden=false;
    openDependencyMenu();
  } else {
    appOpener.click();
  }
}
"#).replace("MARKS", marks).replace("APP_MENU_COMMANDS", &bar);
        draw_keeping("Dec-17-Shared menus", window, &["the-dependency-check.js"], &page);
    }
}

/// **The UI review of 2026-12-17, batch C: Transfers' header and its rows
/// against what is on screen with them** (`Audits/Build/Transfers, Dependency
/// check, Settings and boxes consistent, 2026-12-17 — what landed.md`). The
/// real `transfers.js` beside the real All servers (`ALL_SERVERS_17`), with
/// answers shaped as `src/surface/transfers.rs` sends them.
/// - **C7**: *Show* is Smoozy's own dropdown, the Add box's key control to
///   the pixel — height, type, padding, border, corner, colour and chevron —
///   and its list is that control's list.
/// - **M3**: a long server name, added or renamed, moves neither the filter
///   nor the list; the header stays one line.
/// - **F6**: Tab meets the header's controls left to right.
/// - **W4**: the header ends where the rows end, and where All servers' rows
///   end, at every size.
/// The list stays open through the redraws, Escape and a pick close it.
/// Fails before (the old pages, through `SMOOZY_UI_SIZE_WEB`).
#[test]
fn december_17_transfers_filter_order_and_width_match_the_app() {
    for (window, marks) in DEC_17_WINDOWS {
        let page = format!("{STEADY_SHELL}{A_TRANSFER}{ALL_SERVERS_17}{}", r#"
import * as transfers from './transfers.js';
// All servers' row and its Add box's key control, as `servers.js` draws them.
const serverRow=view.querySelector('.svrow');
const serverRowRight=box(serverRow).right;
document.dispatchEvent(new CustomEvent('servers:add-requested'));
await tick();
const keyFace=document.querySelector('.svserver-form .pick > .pkb');
keyFace.dispatchEvent(new MouseEvent('click',{bubbles:true,detail:1}));
await tick();
const keyList=document.querySelector('.svserver-form .pick .ddl');
const keyRow=keyList&&keyList.querySelector('button');
const keyLook={face:style(keyFace),box:box(keyFace),chevron:getComputedStyle(keyFace.parentElement,'::after'),row:keyRow&&box(keyRow).height,rowStyle:keyRow&&style(keyRow)};
const keyFaceLook=['fontSize','fontWeight','fontFamily','paddingLeft','paddingRight','paddingTop','paddingBottom','borderTopWidth','borderTopColor','borderTopLeftRadius','backgroundColor','color','textAlign'].map(k=>[k,keyLook.face[k]]);
const chevronLook=['content','fontSize','color','right'].map(k=>[k,keyLook.chevron[k]]);
const keyRowLook=keyRow?['fontSize','fontWeight','paddingLeft','paddingTop'].map(k=>[k,keyLook.rowStyle[k]]):[];
document.querySelector('.svserver-form .btn.quiet').click(); await tick();
view.hidden=true;
// Transfers.
const tv=document.createElement('div'); tv.id='transfersview'; main.append(tv);
let lastSaid=null;
const serversInvoke=window.__TAURI__.core.invoke;
const asked=[];
window.__TAURI__.core.invoke=(command,args)=>{
  if(command==='the_transfers_screen'){asked.push(args.showing);return Promise.resolve({...lastSaid,showing:args.showing||''});}
  return serversInvoke(command,args);
};
screen('transfers').itIsDrawn(tv);
const base={heading:'Transfers',caps:words('No speed limit'),settings:'Settings',show:'Show',every_server:'Every server',
  upload_speed:'↑ 9.9 MB/s',download_speed:'↓ 48.1 MB/s',speeds:words('↑ 9.9 MB/s','·','↓ 48.1 MB/s'),showing:'',foot:words(''),the_rails_figure:''};
const requests=[
  aRequestOf('first',{count:words('999 of 3,880 files'),files_toggle:{show:'Show files',hide:'Hide files',initially_open:true},files:[aFileOf('frame_0012.exr')]}),
  aRequestOf('second',{count:words('8 / 12'),files:[]}),
];
const show=(servers)=>{lastSaid={...base,servers,requests};transfers.theScreenIsDrawn(lastSaid);};
const short=[{row:'s1',name:'Night box'},{row:'s2',name:'Overnight box'},{row:'s3',name:'Old 4080'}];
show(short);
const get=s=>tv.querySelector(s);
const head=get('.qhead'), face=get('#tfilter'), pick=face.parentElement;
const stops=()=>[...tv.querySelectorAll('.rqh .mini')].filter(el=>el.textContent==='Stop');
// C7: the filter is the app's own closed control, drawn as the key control.
check(face.tagName==='BUTTON'&&pick.classList.contains('pick')&&face.classList.contains('pkb'),'Show is not Smoozy\'s own dropdown: '+face.tagName);
check(Math.abs(box(face).height-keyLook.box.height)<0.5,'Show is '+box(face).height+' high, the key control '+keyLook.box.height);
for (const [k,v] of keyFaceLook) check(style(face)[k]===v,'Show\'s '+k+' is '+style(face)[k]+', the key control\'s '+v);
for (const [k,v] of chevronLook) check(getComputedStyle(pick,'::after')[k]===v,'Show\'s chevron '+k+' is '+getComputedStyle(pick,'::after')[k]+', the key control\'s '+v);
// M3: one width and one line whatever the servers are called.
const one=s=>new Set([...s.children].filter(c=>box(c).width>0).map(c=>Math.round(box(c).top+box(c).height/2))).size;
const before={face:box(face),list:box(get('#tscroll')),stop:box(stops()[0]),head:box(head)};
// Where the window leaves the header too short for one line, Show starts its
// second line at the title's left, as History's filter line does.
const onTheTitlesLine=Math.abs(box(face).top+box(face).height/2-(box(get('h1')).top+box(get('h1')).height/2))<4;
if (!onTheTitlesLine) check(Math.abs(box(get('.grouper')).left-box(get('h1')).left)<0.5,'Show\'s own line does not start at the title\'s left');
check(box(face).right<=box(head).right-parseFloat(style(head).paddingRight)+0.5,'Show runs into the header\'s edge');
show([...short,{row:'s4',name:'lighting_and_lookdev_render_node_with_a_very_long_name_04'}]);
still(box(face),before.face,'Show with a long name added');
still(box(get('#tscroll')),before.list,'the list with a long name added');
still(box(stops()[0]),before.stop,'the first Stop with a long name added');
still(box(head),before.head,'the header with a long name added');
// The long name picked reads cut short and whole on hover.
show([...short,{row:'s4',name:'lighting_and_lookdev_render_node_with_a_very_long_name_04'}]);
face.click(); await tick();
const list=pick.querySelector('.ddl');
check(shown(list),'Show\'s list did not open');
const rows=[...list.querySelectorAll('button')];
check(rows.length===5&&rows[0].textContent==='Every server'&&rows[0].classList.contains('hd'),'Show\'s list does not start with Every server picked');
check(box(list).right<=innerWidth-7.5&&box(list).left>=7.5&&box(list).bottom<=innerHeight,'Show\'s list leaves the window: '+[box(list).left,box(list).right,box(list).bottom]);
if (keyRow) {
  check(Math.abs(box(rows[1]).height-keyLook.row)<0.5,'a row in Show\'s list is '+box(rows[1]).height+' high, in the key list '+keyLook.row);
  for (const [k,v] of keyRowLook) check(style(rows[1])[k]===v,'a row in Show\'s list has '+k+' '+style(rows[1])[k]+', the key list '+v);
}
// Redraws four times a second leave it open.
show([...short,{row:'s4',name:'lighting_and_lookdev_render_node_with_a_very_long_name_04'}]);
check(shown(list),'a redraw closed Show\'s list');
rows[4].click(); await tick();
check(!shown(list),'a pick did not close the list');
check(asked.pop()==='s4','the pick did not ask for that server: '+asked);
check(face.textContent.startsWith('lighting_and')&&face.title===face.textContent&&face.scrollWidth>face.clientWidth&&style(face).textOverflow==='ellipsis','a long name picked is not cut short with … and whole on hover');
still(box(face),before.face,'Show with a long name picked');
still(box(get('#tscroll')),before.list,'the list with a long name picked');
// The keyboard: Down opens on the shown server, Escape closes on the control.
face.focus(); face.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowDown',bubbles:true}));
check(shown(list)&&document.activeElement===list.querySelector('.hd'),'Down did not open the list on the shown server');
document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));
check(!shown(list)&&document.activeElement===face,'Escape did not close the list onto Show');
// F6: Tab meets the header's controls left to right.
const controls=[...tv.querySelector('.req .rqh').querySelectorAll('button')].filter(b=>box(b).width>0);
const lefts=controls.map(b=>box(b).left);
check(controls.length>=2&&lefts.every((x,i)=>i===0||x>lefts[i-1]),'the header\'s controls in page order are at '+lefts.join(', ')+' ('+controls.map(b=>b.textContent).join(', ')+')');
const toggleAt=controls.findIndex(b=>b.classList.contains('transfer-files-toggle')), stopAt=controls.findIndex(b=>b.textContent==='Stop');
check(toggleAt>=0&&stopAt===toggleAt+1,'Tab does not reach Hide files and then Stop: '+controls.map(b=>b.textContent).join(' | '));
const toggle=controls[toggleAt], toggleBox=box(toggle);
for (const expanded of ['true','false']) {
  if (toggle.getAttribute('aria-expanded')!==expanded) toggle.click();
  const face=toggle.querySelector(expanded==='true'?'.transfer-hide-files':'.transfer-show-files');
  check(style(face).visibility==='visible'&&Math.abs(middleX(textBounds(face))-middleX(box(toggle)))<=1,face.textContent+' is off centre');
  sameButtonBox(toggle,toggleBox,face.textContent);
}
toggle.click();

check(Math.abs(box(stops()[0]).left-box(stops()[1]).left)<0.5,'the Stop buttons do not line up across rows');
// W4: the header ends where the rows end, and where All servers' rows end.
const reqs=[...tv.querySelectorAll('#tscroll > .req')];
check(reqs.every(r=>Math.abs(box(r).right-box(head).right)<0.5),'the header ends at '+box(head).right+', the rows at '+reqs.map(r=>box(r).right).join(', '));
check(Math.abs(box(head).right-serverRowRight)<0.5,'Transfers\' header ends at '+box(head).right+', All servers\' rows at '+serverRowRight);
const lastInRow=box(reqs[1].querySelector('.rqh .rqm'));
if (onTheTitlesLine) check(Math.abs(box(pick).right-lastInRow.right)<0.5,'Show ends at '+box(pick).right+', the row\'s count at '+lastInRow.right);
check(style(head).maxWidth===style(serverRow).maxWidth&&style(reqs[0]).maxWidth===style(serverRow).maxWidth,'the widest line differs: '+[style(head).maxWidth,style(reqs[0]).maxWidth,style(serverRow).maxWidth]);
"#).replace("MARKS", marks);
        draw_keeping("Dec-17-Transfers", window, &["transfers.js"], &page);
    }
}

/// **The UI review of 2026-12-17, batch C: the dependency check's tabs.** The
/// real `the-dependency-check.js`, with tab names shaped as
/// `the_dependency_check_tabs` sends them.
/// - **UI_O3**: two files of one name in folders that differ only at their end
///   (*lighting_sequence_001*, *…_002*) read apart in the strip and in the list
///   behind *N more*: the part that differs is whole in each, and the folder
///   keeps its share of the tab.
/// - **UI_D2**: with many tabs the list behind *N more* stays inside the sheet
///   and scrolls in itself; arrowing to its last item moves neither the tabs
///   nor the sheet.
/// Fails before (the old pages, through `SMOOZY_UI_SIZE_WEB`).
#[test]
fn december_17_dependency_tabs_read_apart_and_their_list_stays_in_the_sheet() {
    for (window, marks) in DEC_17_WINDOWS {
        let page = format!("{STEADY_SHELL}{}", r#"
main.innerHTML='<div id="machineview"><div class="sheetwrap" data-panel="chk"><div class="sheet"><div class="cktabs" role="tablist"></div><div class="shead"><div class="htitle"></div></div><div class="suscroll"></div></div></div></div>';
const sheet=main.querySelector('.sheet'), tabs=sheet.querySelector('.cktabs');
const view=(n)=>({file:[n],said:{the_tabs_mark:''}});
// A name past fourteen letters comes in two parts, as `the_name_cut_in_the_middle` sends it.
const cutName=(name)=>{if(name.length<=14)return ['',''];let at=name.length-10;while('_-. '.includes(name[at])&&at<name.length-7)at+=1;return [name.slice(0,at),name.slice(at)];};
const plain=(name)=>({name,the_names_start:cutName(name)[0],the_names_end:cutName(name)[1],folder:null,the_folders_cut:null,hover:'/w/'+name});
const shot=(n)=>({name:'shot.blend',the_names_start:'',the_names_end:'',folder:'lighting_sequence_00'+n,
  the_folders_cut:{before:'lighting_sequence_',the_part_that_differs:'00'+n,after:''},hover:'/w/lighting_sequence_00'+n+'/shot.blend'});
const a=view(1), b=view(2);
const panel={tabs,words:{more:'more',close:'Close'},views:[a,b],shown:a,names:new Map([['1',shot(1)],['2',shot(2)]])};
ck.theTabRowIsDrawn(panel);
const visible=(el)=>{const r=box(el),t=box(el.closest('.cktab,button'));return r.width>0&&r.left>=t.left-0.5&&r.right<=t.right+0.5&&el.scrollWidth<=el.clientWidth+1;};
const parts=[...tabs.querySelectorAll('.cktab .ktf-differs')];
check(parts.length===2&&parts.every(visible),'the part of the folder that tells the tabs apart is cut: '+parts.map(p=>p.textContent+' '+p.scrollWidth+'/'+p.clientWidth).join(', '));
check(parts.length===2&&parts[0].textContent!==parts[1].textContent,'the two tabs read alike');
// The file's name stays whole: the rest of the folder gives way first.
const namesWhole=()=>[...tabs.querySelectorAll('.cktab')].filter(t=>t.querySelector('.ktf')).every(t=>{const n=t.querySelector('.kth');return n.scrollWidth<=n.clientWidth;});
check(namesWhole(),'shot.blend is cut in its tab');
for (const folder of tabs.querySelectorAll('.cktab .ktf')) check(box(folder).width<=80.5,'a folder takes '+box(folder).width+' of its tab');
const [first,second]=[...tabs.querySelectorAll('.cktab')];
check(Math.abs(box(first).width-box(second).width)<0.5,'the two tabs differ in width');
// Many tabs: the two of one name wait behind N more with the rest.
const many=Array.from({length:25},(_,i)=>view(i+1));
panel.views=many; panel.shown=many[0];
// The first two and the last are of one name: two in the strip, one in the list.
panel.names=new Map(many.map((v,i)=>[String(i+1),i<2?shot(i+1):i===24?shot(3):plain('environment_prop_'+String(i).padStart(2,'0')+'.blend')]));
ck.theTabRowIsDrawn(panel);
const more=tabs.querySelector('.tmore');
check(more&&!more.hidden,'N more is not drawn with 25 tabs');
const tabsAt=box(tabs);
more.click();
const list=tabs.querySelector('.tablist-menu');
check(list&&box(list).height>0,'the list behind N more did not open');
const foot=Math.min(innerHeight,box(sheet).bottom);
check(box(list).bottom<=foot+0.5,'the list runs to '+box(list).bottom+', past the sheet\'s foot at '+foot);
check(box(list).top>=box(tabs).bottom-4,'the list does not start under the tabs');
const listParts=[...list.querySelectorAll('.ktf-differs')];
check(listParts.length===1&&listParts.every(p=>box(p).width>0&&p.scrollWidth<=p.clientWidth+1&&box(p).right<=box(list).right),'the part that differs is cut in the list: '+listParts.map(p=>p.textContent).join(', '));
// The list has the room for the whole folder, so it is not cut there.
const listFolder=list.querySelector('.ktf');
check(listFolder&&listFolder.scrollWidth<=listFolder.clientWidth+1&&[...listFolder.children].every(p=>p.scrollWidth<=p.clientWidth+1),'the folder is cut in the list, which has room for it');
const stripParts=[...tabs.querySelectorAll('.cktab .ktf-differs')];
check(stripParts.length===2&&stripParts.every(visible)&&stripParts[0].textContent!==stripParts[1].textContent,'the two tabs of one name read alike in a full strip');
check(namesWhole(),'shot.blend is cut in a full strip');
const items=[...list.querySelectorAll('button')];
for (let i=0;i<items.length+2;i+=1) document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowDown',bubbles:true,cancelable:true}));
const last=items[items.length-1];
check(document.activeElement===last,'arrowing down did not reach the last item');
still(box(tabs),tabsAt,'the tabs after arrowing to the last item');
check(sheet.scrollTop===0&&main.querySelector('#machineview').scrollTop===0,'the sheet scrolled: '+sheet.scrollTop);
check(box(last).bottom<=box(list).bottom+0.5&&box(last).top>=box(list).top-0.5,'the last item is outside its list\'s view');
"#).replace("MARKS", marks);
        draw_keeping("Dec-17-Dependency tabs", window, &["the-dependency-check.js"], &format!("import * as ck from './the-dependency-check.js';\n{page}"));
    }
}


/// **The UI review of 2026-12-17, batch C: Settings and Telegram.** The real
/// `settings.js` and `telegram.js`, with words as `src/surface/settings.rs`
/// and `src/surface/telegram.rs` send them.
/// - **UI_O6**: no section name is cut, at the chosen section's bold either, and
///   choosing one moves neither the list nor the section beside it.
/// - **P2**: a switch that is off is three to one against the page in both
///   themes, and every switch on the screen, and Render Settings', is one
///   colour off.
/// - **UI_B4**: *A picture every [10] minutes* keeps the field the inline-field
///   gap from its words on both sides, Render Settings' foot's gap.
/// - **F4**: back on Settings with the walkthrough still open, the focus is in
///   the walkthrough, where it was; `web/the-rail.js` asks this of every
///   screen it shows.
/// Fails before (the old pages, through `SMOOZY_UI_SIZE_WEB`).
#[test]
fn december_17_settings_names_switches_and_fields_keep_one_rule() {
    let rail = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("web/the-rail.js")).unwrap();
    let shown_now = rail.find("if (screen.itIsCurrentNow) screen.itIsCurrentNow(which);").expect("the rail shows a screen");
    assert!(rail[shown_now..].find("theBoxLeftOpenTakesTheFocus(screen.host);").is_some_and(|at| at < 200), "the rail does not give an open box the focus back");
    for (window, marks) in DEC_17_WINDOWS {
        let page = format!("{STEADY_SHELL}{APPEARANCE_SAID}{}", r#"
import './settings.js';
import { theBoxLeftOpenTakesTheFocus } from './the-focus-moves.js';
const view=document.createElement('div'); view.id='stgview'; main.append(view);
const stg=screen('settings');
stg.itIsDrawn(view);
const words4={notifications:'Notifications',aJobFinishes:'A job finishes',withTheFrame:'with the last frame, if there is one',aJobFails:'A job fails',
 aConnectionCouldNotBeRestored:'A connection could not be restored',aServerHasHadNothingToDo:'A server has had nothing to do',
 sleep:'Sleep',keepComputerAwake:'Keep computer awake',aJobFailsIsOn:'yes'};
tell('settings:the-screen',{...said(location.hash.slice(1)),...words4});
const nav=view.querySelector('.stgnav'), body=view.querySelector('.stgbody');
const buttons=[...nav.querySelectorAll('button')];
const lines=(el)=>{const r=document.createRange();r.selectNodeContents(el);return new Set([...r.getClientRects()].filter(x=>x.width>0).map(x=>Math.round(x.top))).size;};
const textWidth=(el)=>{const r=document.createRange();r.selectNodeContents(el);return r.getBoundingClientRect().width;};
const room=(b)=>box(b).width-parseFloat(style(b).paddingLeft)-parseFloat(style(b).paddingRight);
const style=(e)=>getComputedStyle(e);
// UI_O6: every name whole on one line, in the chosen bold too.
const navAt=box(nav), bodyAt=box(body), at=buttons.map(box);
for (const b of buttons) {
  check(lines(b)===1&&textWidth(b)<=room(b)+0.5,b.textContent+' is cut or wraps: '+textWidth(b).toFixed(1)+' in '+room(b).toFixed(1));
  check(Math.abs(box(b).height-at[0].height)<0.5&&Math.abs(box(b).left-at[0].left)<0.5,b.textContent+' is not the others\' height and left');
}
const warnings=buttons.find(b=>b.dataset.stg==='s-no');
check(warnings.textContent==='Warnings and notifications','the warnings name is '+warnings.textContent);
warnings.click();
check(warnings.getAttribute('aria-current')==='true'&&style(warnings).fontWeight==='600','Warnings and notifications is not chosen in bold');
check(lines(warnings)===1&&textWidth(warnings)<=room(warnings)+0.5,'chosen, Warnings and notifications is cut: '+textWidth(warnings).toFixed(1)+' in '+room(warnings).toFixed(1));
still(box(nav),navAt,'the section list after choosing');
still(box(body),bodyAt,'the section after choosing');
buttons.forEach((b,i)=>still(box(b),at[i],b.textContent+' after choosing'));
check(box(nav).width>=(innerWidth>900?214:156)-0.5,'the list is narrower than its step: '+box(nav).width);
check(body.scrollWidth<=body.clientWidth+1,'the section beside the list runs sideways: '+body.scrollWidth+' in '+body.clientWidth);
// P2: an off switch reads against the page, and every switch is one rule.
const rgb=(c)=>{const n=c.match(/[\d.]+/g).map(Number);return c.startsWith('color(')?n.slice(0,3).map(v=>v*255):n.slice(0,3);};
const hex=(h)=>{h=h.trim().replace('#','');return [0,2,4].map(i=>parseInt(h.slice(i,i+2),16));};
const lum=([r,g,b])=>[r,g,b].map(v=>{v/=255;return v<=0.03928?v/12.92:Math.pow((v+0.055)/1.055,2.4);}).reduce((a,v,i)=>a+v*[0.2126,0.7152,0.0722][i],0);
const contrast=(a,b)=>{const [x,y]=[lum(a),lum(b)].sort((p,q)=>q-p);return (x+0.05)/(y+0.05);};
const page=hex(style(document.documentElement).getPropertyValue('--bg'));
const offs=[...view.querySelectorAll('.sws:not(.on)')].filter(s=>box(s).width>0);
check(offs.length>=3,'fewer than three switches are off: '+offs.length);
for (const s of offs) check(contrast(rgb(style(s).backgroundColor),page)>=3,'an off switch is '+contrast(rgb(style(s).backgroundColor),page).toFixed(2)+' to 1 against the page');
const elsewhere=document.createElement('div'); elsewhere.className='cols'; elsewhere.innerHTML='<div class="col"><div class="grp"><div class="set"><button class="sws" type="button"><i></i></button></div></div></div>'; main.append(elsewhere);
const renderSwitch=elsewhere.querySelector('.sws');
for (const s of [...offs,renderSwitch]) check(style(s).backgroundColor===style(offs[0]).backgroundColor&&Math.abs(box(s).width-box(offs[0]).width)<0.5,'switches that are off differ: '+style(s).backgroundColor+' and '+style(offs[0]).backgroundColor);
const onSwitch=view.querySelector('.sws.on');
check(onSwitch&&Math.abs(box(onSwitch).width-box(offs[0]).width)<0.5&&style(onSwitch).backgroundColor!==style(offs[0]).backgroundColor,'on and off are not one size in two colours');
elsewhere.remove();
// UI_B4: the minutes field sits one gap from its words, Render Settings' gap.
buttons.find(b=>b.dataset.stg==='s-tg').click();
tell('telegram:the-section',{heading:'Telegram',switchedOn:'yes',theSwitch:'Report to Telegram',bot:'Bot',theBotsUsername:'@render_bot',useAnotherBot:'Change bot or token…',token:'Token',theTokenIsHeld:'••••',whatAJobReports:'What a job reports',
 choiceIs0:'everything',choiceName0:'Everything',choiceWhat0:'progress, frames, a short video and a contact sheet',choiceIs1:'pictures',choiceName1:'Pictures only',choiceWhat1:'the same, without server status',
 choiceIs2:'minutes',choiceName2:'A picture every',choiceWhat2:'the same as Everything, with fewer pictures',choiceIs3:'alerts',choiceName3:'Alerts only',choiceWhat3:'endings and questions',choiceIs4:'off',choiceName4:'Off',choiceWhat4:'no automatic job messages',
 theMinutesChoiceIs:'minutes',minutes:'minutes',theDefaultMinutes:'10',theDefaultIs:'everything'});
const field=view.querySelector('.fmn > .fld');
check(field,'the minutes field is not in its choice');
if (field) {
  const name=field.parentElement, before=field.previousElementSibling, after=field.nextElementSibling;
  const gapBefore=box(field).left-textWidth(before)-box(before).left, gapAfter=box(after).left-box(field).right;
  const foot=document.createElement('span'); foot.className='sftg'; foot.innerHTML='<span class="hintl">Telegram</span><input class="fld w-frame mono" value="10"><span class="hintl">minutes</span>'; main.append(foot);
  const ff=foot.querySelector('input'), fa=ff.nextElementSibling, fb=ff.previousElementSibling;
  const footBefore=box(ff).left-box(fb).right, footAfter=box(fa).left-box(ff).right;
  check(Math.abs(gapBefore-footBefore)<0.6&&Math.abs(gapAfter-footAfter)<0.6&&Math.abs(gapBefore-gapAfter)<0.6,'the minutes field sits '+gapBefore.toFixed(1)+' and '+gapAfter.toFixed(1)+' from its words; Render Settings\' foot '+footBefore.toFixed(1)+' and '+footAfter.toFixed(1));
  check(Math.abs(box(field).top+box(field).height/2-(box(after).top+box(after).height/2))<2,'the field is not on its words\' line');
  foot.remove();
}
// F4: the walkthrough left open takes the focus back on return.
tell('telegram:the-walkthrough',{stage:'paste',makeANewBot:'Make a new bot',useAnExistingBot:'Use an existing bot',cancel:'Cancel',checkBot:'Check bot'});
const walkthrough=document.getElementById('stgbot');
check(walkthrough&&!walkthrough.hidden&&view.contains(walkthrough),'the walkthrough did not open on Settings');
const routes=[...walkthrough.querySelectorAll('.botroute .btn')];
routes[1].focus();
const sidebar=document.createElement('button'); sidebar.textContent='Queue'; document.body.append(sidebar);
sidebar.focus();
stg.itIsPutAway(); view.hidden=true;
view.hidden=false; stg.itIsCurrentNow(); theBoxLeftOpenTakesTheFocus(view);
check(document.activeElement===routes[1],'back on Settings the focus is on '+(document.activeElement.textContent||document.activeElement.tagName)+', not where it was in the walkthrough');
sidebar.focus(); routes[1].disabled=true;
stg.itIsPutAway(); view.hidden=true; view.hidden=false; stg.itIsCurrentNow(); theBoxLeftOpenTakesTheFocus(view);
check(walkthrough.contains(document.activeElement)&&document.activeElement!==routes[1],'with its last control out of reach the focus is not in the walkthrough');
sidebar.remove(); routes[1].disabled=false;
// The picture: Warnings and notifications chosen, its switches off and on.
walkthrough.hidden=true;
warnings.click();
"#).replace("MARKS", marks);
        draw_keeping("Dec-17-Settings", window, &["settings.js"], &page);
    }
}

/// **The UI review of 2026-12-17, batch C: Report a problem and the folder
/// fields.** The real `reporting.js`, `settings.js` and `servers.js`.
/// - **UI_O4**: a long paste grows the field, and the box shows the line the
///   caret is on at once, at the end or back at the start.
/// - **C6**: the three folder fields' *Choose…* — Edit's fallback folder,
///   Settings' download folder and the report's *Save in* — are one button:
///   size, type, colour, ground, border, corner and padding, each centred on
///   its own line.
/// Fails before (the old pages, through `SMOOZY_UI_SIZE_WEB`).
#[test]
fn december_17_report_keeps_its_caret_in_view_and_every_choose_is_one_button() {
    for (window, marks) in DEC_17_WINDOWS {
        let page = format!("{STEADY_SHELL}{APPEARANCE_SAID}{ALL_SERVERS_17}{}", r#"
import './settings.js';
import './the-return-key.js';
import './reporting.js';
// C6: the Edit box's Choose…, then Settings' and the report's.
servers.theEditDialogIsDrawn('s1',{...addWords,heading:wordsOf('Edit',['Night box']),the_name:'Night box',the_host:'render.example.test',
 the_port:'22',the_standard_port:'22',the_username:'root',the_key_identifier:'',the_key_shows_as:'Choose a key…',
 fallback_folder:'Fallback folder',the_fallback_folder:'',the_fallback_placeholder:'Smoozy’s folder',the_fallback_note:'Where jobs go when their output folder can’t be used here.',
 fallback_picker:{choose:'Choose…',can_browse:false,unavailable:'Connect to browse folders.',changed:'Save connection changes to browse folders.'},
 connect_on_launch:'Connect on launch',save:'Save'});
await tick();
const editChoose=document.querySelector('.svfallback-field button');
const look=['width','height','fontSize','fontWeight','fontFamily','color','backgroundColor','borderTopWidth','borderTopColor','borderTopLeftRadius','paddingLeft','paddingTop'];
const editLook=editChoose&&{style:Object.fromEntries(look.map(k=>[k,style(editChoose)[k]]))};
document.querySelectorAll('.modal').forEach(m=>{m.hidden=true;});
view.hidden=true;
const settingsView=document.createElement('div'); settingsView.id='stgview'; main.append(settingsView);
screen('settings').itIsDrawn(settingsView);
tell('settings:the-screen',{...said(location.hash.slice(1)),choose:'Choose…',downloadFolder:'/Users/me/Renders'});
const report={opening:'1',heading:'Report a problem',whatWentWrong:'What went wrong?',choose:'Choose…',saveIn:'Save in',theFolder:'/Users/me/Downloads',save:'Save report',cancel:'Cancel'};
tell('reporting:the-report-box',report);
const settingsChoose=settingsView.querySelector('.stgrow .mini'), reportChoose=document.getElementById('rpchoose');
check(editLook&&shown(settingsChoose)&&shown(reportChoose),'a folder field\'s Choose… is not drawn');
if (editLook) for (const other of [settingsChoose,reportChoose]) {
  for (const k of look) check(style(other)[k]===editLook.style[k],'Choose… differs in '+k+': '+style(other)[k]+' against Edit\'s '+editLook.style[k]);
}
const centred=(b)=>{const line=[...b.parentElement.children].filter(c=>c!==b&&shown(c)).map(box);return line.every(l=>Math.abs((l.top+l.bottom)/2-(box(b).top+box(b).bottom)/2)<1.5);};
check(centred(settingsChoose)&&centred(reportChoose),'a Choose… is off its folder\'s line');
// UI_O4: a long paste keeps the caret in view.
const field=document.getElementById('rpsay'), panel=field.closest('.mbox');
field.focus();
const lines=Array.from({length:60},(_,i)=>(i+1)+'. The frame '+(i+1)+' came back black on the second server.').join('\n');
field.value=lines; field.setSelectionRange(lines.length,lines.length);
field.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertFromPaste'}));
const inner=(b)=>({top:box(b).top+parseFloat(style(b).paddingTop),bottom:box(b).bottom-parseFloat(style(b).paddingBottom)});
const lineHeight=parseFloat(style(field).lineHeight);
const lastLine=box(field).bottom-parseFloat(style(field).paddingBottom)-parseFloat(style(field).borderBottomWidth);
check(box(field).bottom>inner(panel).bottom||panel.scrollTop>0,'the paste did not outgrow the box at this size');
check(lastLine<=inner(panel).bottom+0.5&&lastLine-lineHeight>=inner(panel).top-0.5,'the caret\'s line, '+(lastLine-lineHeight).toFixed(1)+' to '+lastLine.toFixed(1)+', is outside the box\'s view, '+inner(panel).top.toFixed(1)+' to '+inner(panel).bottom.toFixed(1));
field.setSelectionRange(0,0);
field.value='0. '+lines; field.setSelectionRange(3,3);
field.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertText'}));
const firstLine=box(field).top+parseFloat(style(field).paddingTop)+parseFloat(style(field).borderTopWidth);
check(firstLine>=inner(panel).top-0.5&&firstLine+lineHeight<=inner(panel).bottom+0.5,'typed at the start, the caret\'s line is outside the box\'s view');
// The picture: the paste again, its last line in view.
field.value=lines; field.setSelectionRange(lines.length,lines.length);
field.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertFromPaste'}));
check(box(field).bottom-parseFloat(style(field).paddingBottom)-parseFloat(style(field).borderBottomWidth)<=inner(panel).bottom+0.5,'pasted again, the caret\'s line is below the box\'s view');
"#).replace("MARKS", marks);
        draw_keeping("Dec-17-Report and Choose", window, &["settings.js"], &page);
    }
}

/// **The render completion review's new lines at the smallest window**, with
/// long names: nothing runs out of its place sideways.
#[test]
fn the_completion_reviews_lines_fit_the_smallest_window() {
    draw("completion review, Queue", (740, 560), r#"
import './the-queue.js';
window.__TAURI__.core.invoke=(command)=>Promise.resolve(command==='what_a_reconnect_stops'?'Stops pending uploads and manual downloads.':command==='the_pane_layout'?{seams:[]}:null);
host.style.display='none';
const shell=app('s1 s2 s3');shell.style.cssText='height:100%;grid-template-rows:minmax(0,1fr)';
shell.innerHTML='<div class="body"><nav class="rail"></nav><main class="main"></main></div>';
const view=shell.querySelector('main');
screen('queue').itIsDrawn(view);
tell('queue:the-queue',{theHeading:'Queue',lineCount:'1',line0Server:'s1',line0Name:'Studio GPU',rowCount:'1',row0Job:'j',row0Line:'0',row0Name:'A very long project name for product spins',
 entryJob:'j',entryName:'A very long project name for product spins',entryReconnectServer:'s1',reconnect:'Reconnect',
 downloadingHeading:'Downloading',framesAsTheyRender:'Download frames as they render',downloadingOn:'yes',downloadingEverything:'All formats',downloadingDone:'1',downloadingOf:'2',ofWord:'of',downloadedWord:'files downloaded',alreadyPresent:'1',alreadyPresentWord:'already present',couldNotDownload:'1',couldNotDownloadWord:"file couldn't be downloaded",
 thePartConfirmed:'1',thePartOf:'3',thePartSays:'scenes are confirmed submitted',thePartSecond:'Connection lost during submission.',thePartNotKnownName:'Unknown',thePartNotKnownWhy:'Not confirmed. Won’t be sent again while unknown.',partNotKnownCount:'1',partNotKnown0:'Hall',thePartControl:'Submit the remaining scenes',thePartWaitsFor:'Waiting for scene status.',hide:'Hide'});
await new Promise(done=>setTimeout(done,50));
const said=view.textContent;
for(const words of ['Stops pending uploads and manual downloads.','1 of 2 files downloaded · 1 already present','Waiting for scene status.'])check(said.includes(words),'missing: '+words);
for(const one of view.querySelectorAll('.ax-why,.bar-note,.qbacts,.qpn')){const edge=box(one);check(edge.right<=740.5&&edge.left>=-0.5,(one.className)+' runs past the window: '+edge.left+' to '+edge.right);}
"#);
    draw_keeping("completion review, Transfers", (740, 560), &["transfers.js"], &format!("{A_TRANSFER}{}", r#"
import * as transfers from './transfers.js';
host.style.display='none';
const holder=document.createElement('div');holder.id='tscroll';holder.style.width='560px';document.body.prepend(holder);
const words=(said)=>({pieces:[{said,value:null,joins:false,binds:false,moment:false}]});
const line=(tone,said)=>({tone,words:words(said),link:null,due_at:null,cross:null});
for(const [id,lines,more] of [
 ['r1',[line('amber2','Download stalled.'),line('plain','Skips existing files. Auto-download stays unchanged.')],{also:{label:'Download all formats',act:'download-remaining'},control:{label:'Turn off',act:'turn-off'}}],
 ['r2',[line('bad2','Download folder not found. Restore it to resume.'),line('plain','To use another folder, open the job and choose Download all to… It downloads all formats.')],{}],
 ['r3',[line('plain','To finish, open the job and choose Download all to…, this folder, then Skip existing.')],{collapsed:true,files:[]}],
])holder.append(transfers.aRequest(aRequestOf(id,{lines,...more})));
for(const one of holder.querySelectorAll('.rqs,button')){const edge=box(one);check(edge.right<=box(holder).right+0.5,(one.textContent)+' runs past its request');}
"#));
}
