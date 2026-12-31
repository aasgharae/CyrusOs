#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use serde::Serialize;
use std::{fs, path::PathBuf, process::Command};
use sysinfo::System;
#[derive(Serialize)]
struct FileEntry { name:String, path:String, is_dir:bool, size:u64 }
#[derive(Serialize)]
struct SystemOverview { os:String, host:String, cpu:String, memory_total:u64, memory_used:u64 }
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
fn open_path(path:String)->Result<(),String>{let target=PathBuf::from(&path);if !target.exists(){return Err("The selected item no longer exists".into())}Command::new("explorer.exe").arg(target).spawn().map(|_|()).map_err(|e|format!("Windows could not open this item: {e}"))}
#[tauri::command]
fn system_overview()->SystemOverview{let mut s=System::new_all();s.refresh_all();SystemOverview{os:System::long_os_version().unwrap_or_else(||"Windows".into()),host:System::host_name().unwrap_or_else(||"This PC".into()),cpu:s.cpus().first().map(|c|c.brand().to_string()).unwrap_or_else(||"Unknown CPU".into()),memory_total:s.total_memory(),memory_used:s.used_memory()}}
fn main(){tauri::Builder::default().invoke_handler(tauri::generate_handler![list_directory,open_path,system_overview]).run(tauri::generate_context!()).expect("error while running Cyrus Desktop");}