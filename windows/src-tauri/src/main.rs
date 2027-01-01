#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use serde::Serialize;
use std::{fs, path::PathBuf, process::Command};
use sysinfo::System;
#[derive(Serialize)] struct FileEntry { name:String, path:String, is_dir:bool, size:u64 }
#[derive(Serialize)] struct SystemOverview { os:String, host:String, cpu:String, memory_total:u64, memory_used:u64 }
#[derive(Serialize)] struct AppEntry { name:String, path:String }
#[derive(Serialize)] struct ProcessEntry { pid:u32, name:String, cpu:f32, memory:u64 }
#[derive(Serialize)] struct KnownLocation { name:String, path:String, icon:String }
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
fn create_directory(parent:String,name:String)->Result<(),String>{
 let clean=name.trim();
 if clean.is_empty() || clean=="." || clean==".." || clean.contains('\\') || clean.contains('/') || clean.contains(':') {return Err("Enter a valid folder name without path separators".into())}
 let base=PathBuf::from(parent).canonicalize().map_err(|e|format!("Cannot open parent folder: {e}"))?;
 if !base.is_dir(){return Err("The parent path is not a folder".into())}
 fs::create_dir(base.join(clean)).map_err(|e|format!("Could not create folder: {e}"))
}
#[tauri::command]
fn open_path(path:String)->Result<(),String>{let target=PathBuf::from(&path);if !target.exists(){return Err("The selected item no longer exists".into())}Command::new("explorer.exe").arg(target).spawn().map(|_|()).map_err(|e|format!("Windows could not open this item: {e}"))}
fn collect_shortcuts(root:PathBuf,depth:u8,out:&mut Vec<AppEntry>){if depth==0{return}let Ok(entries)=fs::read_dir(root)else{return};for entry in entries.flatten(){let path=entry.path();if path.is_dir(){collect_shortcuts(path,depth-1,out);continue}let ext=path.extension().and_then(|v|v.to_str()).unwrap_or("").to_ascii_lowercase();if ext=="lnk"||ext=="url"{let name=path.file_stem().and_then(|v|v.to_str()).unwrap_or("Application").to_string();out.push(AppEntry{name,path:path.to_string_lossy().into_owned()})}}}
#[tauri::command]
fn list_apps()->Vec<AppEntry>{let mut apps=Vec::new();for key in ["APPDATA","PROGRAMDATA"]{if let Some(base)=std::env::var_os(key){collect_shortcuts(PathBuf::from(base).join("Microsoft").join("Windows").join("Start Menu").join("Programs"),5,&mut apps)}}apps.sort_by(|a,b|a.name.to_lowercase().cmp(&b.name.to_lowercase()));apps.dedup_by(|a,b|a.name.eq_ignore_ascii_case(&b.name));apps}
#[tauri::command]
fn launch_app(path:String)->Result<(),String>{let target=PathBuf::from(&path);if !target.is_file(){return Err("Application shortcut was not found".into())}let ext=target.extension().and_then(|v|v.to_str()).unwrap_or("").to_ascii_lowercase();if ext!="lnk"&&ext!="url"{return Err("Only Start Menu shortcuts can be launched".into())}Command::new("explorer.exe").arg(target).spawn().map(|_|()).map_err(|e|format!("Could not launch application: {e}"))}
#[tauri::command]
fn open_settings(page:String)->Result<(),String>{let uri=match page.as_str(){"system"=>"ms-settings:about","display"=>"ms-settings:display","sound"=>"ms-settings:sound","network"=>"ms-settings:network","apps"=>"ms-settings:appsfeatures","personalization"=>"ms-settings:personalization","updates"=>"ms-settings:windowsupdate","privacy"=>"ms-settings:privacy",_=>return Err("Unsupported Windows settings page".into())};Command::new("explorer.exe").arg(uri).spawn().map(|_|()).map_err(|e|format!("Could not open Windows Settings: {e}"))}
#[tauri::command]
fn system_overview()->SystemOverview{let mut s=System::new_all();s.refresh_all();SystemOverview{os:System::long_os_version().unwrap_or_else(||"Windows".into()),host:System::host_name().unwrap_or_else(||"This PC".into()),cpu:s.cpus().first().map(|c|c.brand().to_string()).unwrap_or_else(||"Unknown CPU".into()),memory_total:s.total_memory(),memory_used:s.used_memory()}}
#[tauri::command]
fn list_processes()->Vec<ProcessEntry>{let mut s=System::new_all();s.refresh_all();let mut rows:Vec<ProcessEntry>=s.processes().iter().map(|(pid,p)|ProcessEntry{pid:pid.as_u32(),name:p.name().to_string_lossy().into_owned(),cpu:p.cpu_usage(),memory:p.memory()}).collect();rows.sort_by(|a,b|b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal));rows.truncate(250);rows}
fn main(){tauri::Builder::default().invoke_handler(tauri::generate_handler![list_directory,known_locations,list_drives,create_directory,open_path,list_apps,launch_app,open_settings,list_processes,system_overview]).run(tauri::generate_context!()).expect("error while running Cyrus Desktop");}