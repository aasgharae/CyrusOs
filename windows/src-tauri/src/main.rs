#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use serde::{Deserialize, Serialize};
use tauri::{Manager, WindowEvent};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
use winreg::RegKey;
use std::{fs, path::PathBuf, process::Command};
use sysinfo::System;
#[derive(Serialize)] struct FileEntry { name:String, path:String, is_dir:bool, size:u64 }
#[derive(Serialize)] struct SystemOverview { os:String, host:String, cpu:String, memory_total:u64, memory_used:u64 }
#[derive(Serialize)] struct AppEntry { name:String, path:String }
#[derive(Serialize)] struct ProcessEntry { pid:u32, name:String, cpu:f32, memory:u64 }
#[derive(Serialize)] struct KnownLocation { name:String, path:String, icon:String }
#[derive(Serialize)] struct DesktopEntry { name:String, path:String, is_dir:bool }
#[derive(Serialize)] struct DriveEntry { name:String, path:String, total:u64, available:u64 }
#[tauri::command]
fn list_directory(path:Option<String>)->Result<Vec<FileEntry>,String>{
 let target=match path {Some(v) if !v.trim().is_empty()=>PathBuf::from(v),_=>std::env::var_os("USERPROFILE").map(PathBuf::from).ok_or_else(||"Windows user profile is unavailable".to_string())?};
 let canonical=target.canonicalize().map_err(|e|format!("Cannot open folder: {e}"))?;
 if !canonical.is_dir(){return Err("The selected path is not a folder".into())}
 let entries=fs::read_dir(&canonical).map_err(|e|format!("Cannot read folder: {e}"))?;
 let mut result=Vec::new();
 for entry in entries.flatten(){let path=entry.path();let metadata=match entry.metadata(){Ok(v)=>v,Err(_)=>continue};result.push(FileEntry{name:entry.file_name().to_string_lossy().into_owned(),path:path.to_string_lossy().into_owned(),is_dir:metadata.is_dir(),size:if metadata.is_file(){metadata.len()}else{0}});}
 result.sort_by(|a,b|b.is_dir.cmp(&a.is_dir).then_with(||a.name.to_lowercase().cmp(&b.name.to_lowercase())));Ok(result)
}
#[tauri::command]
fn known_locations()->Vec<KnownLocation>{
 let Some(home)=std::env::var_os("USERPROFILE").map(PathBuf::from) else{return Vec::new()};
 [("Home","", "⌂"),("Desktop","Desktop","▣"),("Documents","Documents","▤"),("Downloads","Downloads","↓"),("Pictures","Pictures","▧"),("Music","Music","♫"),("Videos","Videos","▶")].iter().filter_map(|(name,folder,icon)|{
  let path=if folder.is_empty(){home.clone()}else{home.join(folder)};
  if path.is_dir(){Some(KnownLocation{name:(*name).into(),path:path.to_string_lossy().into_owned(),icon:(*icon).into()})}else{None}
 }).collect()
}
#[tauri::command]
fn list_drives()->Vec<DriveEntry>{
 let disks=sysinfo::Disks::new_with_refreshed_list();
 let mut result:Vec<DriveEntry>=disks.list().iter().map(|d|{let path=d.mount_point().to_string_lossy().into_owned();let name=if path.contains(":\\"){format!("Local Disk ({})",&path[..2])}else{d.name().to_string_lossy().into_owned()};DriveEntry{name,path,total:d.total_space(),available:d.available_space()}}).collect();
 result.sort_by(|a,b|a.path.to_lowercase().cmp(&b.path.to_lowercase()));result
}
#[tauri::command]
fn list_desktop_items()->Vec<DesktopEntry>{
 let mut roots=Vec::new();
 if let Some(home)=std::env::var_os("USERPROFILE"){roots.push(PathBuf::from(home).join("Desktop"));}
 if let Some(public)=std::env::var_os("PUBLIC"){roots.push(PathBuf::from(public).join("Desktop"));}
 let mut items=Vec::new();
 for root in roots {
  let Ok(entries)=fs::read_dir(root) else{continue};
  for entry in entries.flatten(){
   let path=entry.path();
   let Ok(meta)=entry.metadata() else{continue};
   let name=entry.file_name().to_string_lossy().into_owned();
   if name.starts_with('.') {continue}
   items.push(DesktopEntry{name,path:path.to_string_lossy().into_owned(),is_dir:meta.is_dir()});
  }
 }
 items.sort_by(|a,b|a.name.to_lowercase().cmp(&b.name.to_lowercase()));
 items.dedup_by(|a,b|a.path.eq_ignore_ascii_case(&b.path));
 items
}
#[tauri::command]
fn power_action(action:String)->Result<(),String>{
 match action.as_str(){
  "lock"=>Command::new("rundll32.exe").args(["user32.dll,LockWorkStation"]).spawn().map(|_|()).map_err(|e|format!("Could not lock Windows: {e}")),
  "signout"=>Command::new("shutdown.exe").args(["/l"]).spawn().map(|_|()).map_err(|e|format!("Could not sign out: {e}")),
  "restart"=>Command::new("shutdown.exe").args(["/r","/t","0"]).spawn().map(|_|()).map_err(|e|format!("Could not restart Windows: {e}")),
  "shutdown"=>Command::new("shutdown.exe").args(["/s","/t","0"]).spawn().map(|_|()).map_err(|e|format!("Could not shut down Windows: {e}")),
  _=>Err("Unsupported power action".into())
 }
}
#[tauri::command]
fn create_directory(parent:String,name:String)->Result<(),String>{
 let clean=name.trim();
 if clean.is_empty() || clean=="." || clean==".." || clean.contains('\\') || clean.contains('/') || clean.contains(':') {return Err("Enter a valid folder name without path separators".into())}
 let base=PathBuf::from(parent).canonicalize().map_err(|e|format!("Cannot open parent folder: {e}"))?;
 if !base.is_dir(){return Err("The parent path is not a folder".into())}
 fs::create_dir(base.join(clean)).map_err(|e|format!("Could not create folder: {e}"))
}
#[tauri::command]
fn open_path(path:String)->Result<(),String>{let target=PathBuf::from(&path);if !target.exists(){return Err("The selected item no longer exists".into())}open::that(target).map_err(|e|format!("Windows could not open this item: {e}"))}
fn collect_shortcuts(root:PathBuf,depth:u8,out:&mut Vec<AppEntry>){if depth==0{return}let Ok(entries)=fs::read_dir(root)else{return};for entry in entries.flatten(){let path=entry.path();if path.is_dir(){collect_shortcuts(path,depth-1,out);continue}let ext=path.extension().and_then(|v|v.to_str()).unwrap_or("").to_ascii_lowercase();if ext=="lnk"||ext=="url"{let name=path.file_stem().and_then(|v|v.to_str()).unwrap_or("Application").to_string();out.push(AppEntry{name,path:path.to_string_lossy().into_owned()})}}}
#[tauri::command]
fn list_apps()->Vec<AppEntry>{let mut apps=Vec::new();for key in ["APPDATA","PROGRAMDATA"]{if let Some(base)=std::env::var_os(key){collect_shortcuts(PathBuf::from(base).join("Microsoft").join("Windows").join("Start Menu").join("Programs"),5,&mut apps)}}apps.sort_by(|a,b|a.name.to_lowercase().cmp(&b.name.to_lowercase()));apps.dedup_by(|a,b|a.name.eq_ignore_ascii_case(&b.name));apps}
#[tauri::command]
fn launch_app(path:String)->Result<(),String>{let target=PathBuf::from(&path);if !target.is_file(){return Err("Application shortcut was not found".into())}let ext=target.extension().and_then(|v|v.to_str()).unwrap_or("").to_ascii_lowercase();if ext!="lnk"&&ext!="url"{return Err("Only Start Menu shortcuts can be launched".into())}open::that(target).map_err(|e|format!("Could not launch application: {e}"))}
#[tauri::command]
fn open_settings(page:String)->Result<(),String>{let uri=match page.as_str(){"system"=>"ms-settings:about","display"=>"ms-settings:display","sound"=>"ms-settings:sound","network"=>"ms-settings:network","apps"=>"ms-settings:appsfeatures","personalization"=>"ms-settings:personalization","updates"=>"ms-settings:windowsupdate","privacy"=>"ms-settings:privacy",_=>return Err("Unsupported Windows settings page".into())};open::that(uri).map_err(|e|format!("Could not open Windows Settings: {e}"))}
#[tauri::command]
fn system_overview()->SystemOverview{let mut s=System::new_all();s.refresh_all();SystemOverview{os:System::long_os_version().unwrap_or_else(||"Windows".into()),host:System::host_name().unwrap_or_else(||"This PC".into()),cpu:s.cpus().first().map(|c|c.brand().to_string()).unwrap_or_else(||"Unknown CPU".into()),memory_total:s.total_memory(),memory_used:s.used_memory()}}
#[tauri::command]
fn list_processes()->Vec<ProcessEntry>{let mut s=System::new_all();s.refresh_all();let mut rows:Vec<ProcessEntry>=s.processes().iter().map(|(pid,p)|ProcessEntry{pid:pid.as_u32(),name:p.name().to_string_lossy().into_owned(),cpu:p.cpu_usage(),memory:p.memory()}).collect();rows.sort_by(|a,b|b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal));rows.truncate(250);rows}
#[derive(Serialize, Deserialize)]
struct ShellBackup { original: Option<String> }
const SHELL_POLICY_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\System";
fn shell_backup_path() -> Result<PathBuf,String> {
 let base=std::env::var_os("LOCALAPPDATA").map(PathBuf::from).ok_or_else(||"LOCALAPPDATA is unavailable".to_string())?;
 let dir=base.join("CyrusDesktop"); fs::create_dir_all(&dir).map_err(|e|e.to_string())?; Ok(dir.join("shell-backup.json"))
}
#[tauri::command]
fn shell_status() -> Result<bool,String> {
 let hkcu=RegKey::predef(HKEY_CURRENT_USER);
 let key=match hkcu.open_subkey_with_flags(SHELL_POLICY_KEY,KEY_READ){Ok(k)=>k,Err(_)=>return Ok(false)};
 let value:String=key.get_value("Shell").unwrap_or_default();
 let exe=std::env::current_exe().map_err(|e|e.to_string())?;
 Ok(value.to_lowercase().contains(&exe.to_string_lossy().to_lowercase()) && value.contains("--cyrus-shell-host"))
}
#[tauri::command]
fn enable_shell() -> Result<(),String> {
 let exe=std::env::current_exe().map_err(|e|e.to_string())?;
 let backup_path=shell_backup_path()?;
 let hkcu=RegKey::predef(HKEY_CURRENT_USER);
 let key=hkcu.open_subkey_with_flags(SHELL_POLICY_KEY,KEY_READ).ok();
 let original=key.and_then(|k|k.get_value::<String,_>("Shell").ok());
 if !backup_path.exists() {
  let backup=ShellBackup{original};
  fs::write(&backup_path,serde_json::to_vec_pretty(&backup).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 }
 let (key,_)=hkcu.create_subkey(SHELL_POLICY_KEY).map_err(|e|format!("Cannot open the current-user shell policy: {e}"))?;
 let command=format!("\"{}\" --cyrus-shell-host",exe.display());
 key.set_value("Shell",&command).map_err(|e|format!("Cannot register Cyrus as this user's shell: {e}"))
}
#[tauri::command]
fn disable_shell() -> Result<(),String> {
 let backup_path=shell_backup_path()?;
 let hkcu=RegKey::predef(HKEY_CURRENT_USER);
 let key=hkcu.create_subkey(SHELL_POLICY_KEY).map_err(|e|e.to_string())?.0;
 if backup_path.exists() {
  let raw=fs::read(&backup_path).map_err(|e|e.to_string())?;
  let backup:ShellBackup=serde_json::from_slice(&raw).map_err(|e|format!("Shell backup is unreadable; refusing to overwrite it: {e}"))?;
  match backup.original {Some(value)=>key.set_value("Shell",&value).map_err(|e|e.to_string())?,None=>{let _=key.delete_value("Shell");}}
  fs::remove_file(&backup_path).map_err(|e|e.to_string())?;
 } else { let _=key.delete_value("Shell"); }
 Ok(())
}
fn run_shell_host() {
 let Ok(exe)=std::env::current_exe() else { return };
 let result=Command::new(exe).arg("--cyrus-shell").spawn().and_then(|mut child|child.wait());
 // If Cyrus exits or fails to start, restore a usable Windows desktop for this session.
 let _=result;
 // Restore the user's previous shell policy before falling back to Explorer.
 // Without this, the next sign-in could launch Cyrus again and repeat a crash loop.
 let _=disable_shell();
 let _=Command::new("explorer.exe").spawn();
}


fn copy_tree(source:&std::path::Path,destination:&std::path::Path)->Result<(),String>{
 let meta=fs::symlink_metadata(source).map_err(|e|e.to_string())?;
 if meta.file_type().is_symlink(){return Err("Copying symbolic links is not supported".into())}
 if meta.is_file(){fs::copy(source,destination).map_err(|e|format!("Copy failed: {e}"))?;return Ok(())}
 if !meta.is_dir(){return Err("Unsupported file type".into())}
 fs::create_dir(destination).map_err(|e|format!("Cannot create destination folder: {e}"))?;
 for item in fs::read_dir(source).map_err(|e|e.to_string())?{
  let item=item.map_err(|e|e.to_string())?;
  copy_tree(&item.path(),&destination.join(item.file_name()))?;
 }
 Ok(())
}
#[tauri::command]
fn rename_path(path:String,new_name:String)->Result<(),String>{
 let name=new_name.trim();
 if name.is_empty()||name=="."||name==".."||name.contains('\\')||name.contains('/')||name.contains(':'){return Err("Enter a valid new name".into())}
 let source=PathBuf::from(path);
 let meta=fs::symlink_metadata(&source).map_err(|e|format!("Cannot inspect item: {e}"))?;
 if meta.file_type().is_symlink(){return Err("Renaming symbolic links is disabled".into())}
 let parent=source.parent().ok_or("Cannot determine parent folder")?;
 let dest=parent.join(name);
 if dest.exists(){return Err("An item with that name already exists".into())}
 fs::rename(source,dest).map_err(|e|format!("Rename failed: {e}"))
}
#[tauri::command]
fn copy_path(source:String,destination_folder:String)->Result<(),String>{
 let src=PathBuf::from(source).canonicalize().map_err(|e|format!("Cannot open source: {e}"))?;
 let dest_dir=PathBuf::from(destination_folder).canonicalize().map_err(|e|format!("Cannot open destination: {e}"))?;
 if !dest_dir.is_dir(){return Err("Destination must be a folder".into())}
 if dest_dir.starts_with(&src){return Err("Cannot copy a folder into itself".into())}
 let name=src.file_name().ok_or("Invalid source name")?;
 let dest=dest_dir.join(name);
 if dest.exists(){return Err("Destination already contains an item with that name".into())}
 match copy_tree(&src,&dest) {
  Ok(())=>Ok(()),
  Err(error)=>{ let _=if dest.is_dir(){fs::remove_dir_all(&dest)}else{fs::remove_file(&dest)}; Err(error) }
 }
}
#[tauri::command]
fn move_path(source:String,destination_folder:String)->Result<(),String>{
 let src=PathBuf::from(source).canonicalize().map_err(|e|format!("Cannot open source: {e}"))?;
 let dest_dir=PathBuf::from(destination_folder).canonicalize().map_err(|e|format!("Cannot open destination: {e}"))?;
 if !dest_dir.is_dir(){return Err("Destination must be a folder".into())}
 if dest_dir.starts_with(&src){return Err("Cannot move a folder into itself".into())}
 let name=src.file_name().ok_or("Invalid source name")?;
 let dest=dest_dir.join(name);
 if dest.exists(){return Err("Destination already contains an item with that name".into())}
 match fs::rename(&src,&dest) {
  Ok(())=>Ok(()),
  Err(rename_error)=>{
   copy_tree(&src,&dest).map_err(|copy_error|format!("Move failed; rename: {rename_error}; copy: {copy_error}"))?;
   if let Err(trash_error)=trash::delete(&src) {
    let _=if dest.is_dir(){fs::remove_dir_all(&dest)}else{fs::remove_file(&dest)};
    return Err(format!("Copied item but could not move the original to the Recycle Bin: {trash_error}"));
   }
   Ok(())
  }
 }
}
#[tauri::command]
fn recycle_path(path:String)->Result<(),String>{
 let target=PathBuf::from(path);
 let meta=fs::symlink_metadata(&target).map_err(|e|format!("Cannot inspect item: {e}"))?;
 if meta.file_type().is_symlink(){return Err("Recycling symbolic links is disabled".into())}
 trash::delete(&target).map_err(|e|format!("Could not move item to the Recycle Bin: {e}"))
}

#[tauri::command]
fn image_thumbnail(path:String)->Result<Option<String>,String>{
 let target=PathBuf::from(path);
 let meta=target.metadata().map_err(|e|format!("Cannot inspect file: {e}"))?;
 if !meta.is_file(){return Ok(None)}
 if meta.len()>50*1024*1024{return Ok(None)}
 let ext=target.extension().and_then(|v|v.to_str()).unwrap_or("").to_ascii_lowercase();
 if !["jpg","jpeg","png","gif","bmp","webp"].contains(&ext.as_str()){return Ok(None)}
 let img=match image::open(&target){Ok(v)=>v,Err(_)=>return Ok(None)};
 let thumb=img.thumbnail(160,120).to_rgb8();
 let mut bytes=std::io::Cursor::new(Vec::new());
 image::DynamicImage::ImageRgb8(thumb).write_to(&mut bytes,image::ImageFormat::Jpeg).map_err(|e|e.to_string())?;
 use base64::Engine;
 Ok(Some(format!("data:image/jpeg;base64,{}",base64::engine::general_purpose::STANDARD.encode(bytes.into_inner()))))
}

fn main(){
 if std::env::args().any(|a|a=="--restore-shell"){let _=disable_shell();let _=Command::new("explorer.exe").spawn();return}
 if std::env::args().any(|a|a=="--cyrus-shell-host"){run_shell_host();return}
 let shell_mode=std::env::args().any(|a|a=="--cyrus-shell");
 tauri::Builder::default()
  .setup(move |app| {
   if let Some(window)=app.get_webview_window("main") {
    if shell_mode { window.set_fullscreen(true)?; }
    let close_window=window.clone();
    let is_shell_mode=shell_mode;
    window.on_window_event(move |event| {
     if let WindowEvent::CloseRequested { api, .. } = event {
      if !is_shell_mode { api.prevent_close(); let _=close_window.hide(); }
     }
    });
   }
   let show=MenuItem::with_id(app,"show","Open Cyrus Desktop",true,None::<&str>)?;
   let quit=MenuItem::with_id(app,"quit","Exit Cyrus Desktop",true,None::<&str>)?;
   let menu=Menu::with_items(app,&[&show,&quit])?;
   if let Some(icon)=app.default_window_icon().cloned() {
    TrayIconBuilder::new().icon(icon).tooltip("Cyrus Desktop").menu(&menu).on_menu_event(|app,event| {
     match event.id.as_ref() {
      "show"=>if let Some(window)=app.get_webview_window("main"){let _=window.show();let _=window.set_focus();},
      "quit"=>app.exit(0),
      _=>{}
     }
    }).build(app)?;
   }
   Ok(())
  })
  .invoke_handler(tauri::generate_handler![list_directory,rename_path,copy_path,move_path,recycle_path,image_thumbnail,known_locations,list_drives,list_desktop_items,power_action,create_directory,open_path,list_apps,launch_app,open_settings,list_processes,system_overview,shell_status,enable_shell,disable_shell])
  .run(tauri::generate_context!()).expect("error while running Cyrus Desktop");
}