// Silent official background, cached and verified in small resumable pieces.
use crate::{news,repo,storage};
use serde::Deserialize;
use std::{fs,path::{Path,PathBuf},sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},thread,time::{Duration,Instant}};
use windows::{core::{Interface,PCWSTR},Win32::{Media::MediaFoundation::*,System::Com::{CoInitializeEx,CoUninitialize,COINIT_MULTITHREADED}}};
use std::os::windows::ffi::OsStrExt;
const HOST:&str="raw.githubusercontent.com";
const BASE:&str="/EchoesQQ/Lockdown-Localization-launcher/main/Media";
const W:usize=960;
const H:usize=540;
pub const FRAME_W:i32=900;
pub const FRAME_H:i32=540;
#[derive(Deserialize)]struct Part{name:String,size:usize,sha256:String}
#[derive(Deserialize)]struct Manifest{schema:u32,name:String,size:usize,sha256:String,parts:Vec<Part>,width:u32,height:u32,fps:u32,audio:bool}
fn digest(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn verified(path:&Path,size:usize,hash:&str)->Option<Vec<u8>>{
 if fs::metadata(path).ok()?.len()!=size as u64{return None}
 fs::read(path).ok().filter(|b|repo::hash(b)==hash)
}
fn prepare(root:&Path,stop:&AtomicBool)->Result<PathBuf,String>{
 let m:Manifest=serde_json::from_slice(include_bytes!("../assets/video_manifest.json")).map_err(|e|e.to_string())?;
 if m.schema!=1||m.name!="background.mp4"||m.size==0||m.size>48*1024*1024||!digest(&m.sha256)||m.width!=W as u32||m.height!=H as u32||m.fps!=24||m.audio||m.parts.is_empty()||m.parts.len()>96||m.parts.iter().map(|p|p.size).sum::<usize>()!=m.size{return Err("Invalid background metadata".into())}
 let dir=root.join("media").join(&m.sha256[..16]);let file=dir.join(&m.name);
 if verified(&file,m.size,&m.sha256).is_some(){return Ok(file)}
 let mut full=Vec::with_capacity(m.size);
 for (i,p) in m.parts.iter().enumerate(){
  if stop.load(Ordering::Relaxed){return Err("Stopped".into())}
  if p.name!=format!("background.mp4.part{:02}",i+1)||p.size==0||p.size>524288||!digest(&p.sha256){return Err("Invalid background part".into())}
  let local=dir.join("parts").join(&p.name);let data=match verified(&local,p.size,&p.sha256){Some(b)=>b,None=>{
   let b=news::net::request_limit(HOST,&format!("{BASE}/{}",p.name),None,p.size)?;
   if b.len()!=p.size||repo::hash(&b)!=p.sha256{return Err("Background part SHA-256 mismatch".into())}
   storage::atomic_write(&local,&b).map_err(|e|e.to_string())?;b
  }};full.extend_from_slice(&data);
 }
 if full.len()!=m.size||repo::hash(&full)!=m.sha256{return Err("Background SHA-256 mismatch".into())}
 storage::atomic_write(&file,&full).map_err(|e|e.to_string())?;Ok(file)
}
pub struct Background{active:Arc<AtomicBool>,stop:Arc<AtomicBool>,latest:Arc<Mutex<Option<Arc<Vec<u8>>>>>}
impl Background{
 pub fn start()->Self{
  let active=Arc::new(AtomicBool::new(true));let stop=Arc::new(AtomicBool::new(false));let latest=Arc::new(Mutex::new(None));
  let (a,s,f)=(active.clone(),stop.clone(),latest.clone());
  thread::spawn(move||{
   let result=(||->Result<(),String>{let root=storage::root().ok_or("No launcher cache")?;let file=prepare(&root,&s)?;decode(&file,&a,&s,&f)})();
   if let Err(e)=result{if !s.load(Ordering::Relaxed){storage::log_error(&format!("Background video: {e}"));}}
   if let Ok(mut frame)=f.lock(){*frame=None;}
  });
  Self{active,stop,latest}
 }
 pub fn set_active(&self,active:bool){self.active.store(active,Ordering::Relaxed);}
 pub fn frame(&self)->Option<Arc<Vec<u8>>>{self.latest.try_lock().ok()?.clone()}
}
impl Drop for Background{fn drop(&mut self){self.stop.store(true,Ordering::Relaxed);self.active.store(false,Ordering::Relaxed);}}
struct Com;
impl Drop for Com{fn drop(&mut self){unsafe{CoUninitialize()}}}
struct Mf;
impl Drop for Mf{fn drop(&mut self){unsafe{let _=MFShutdown();}}}
fn decode(file:&Path,active:&AtomicBool,stop:&AtomicBool,latest:&Mutex<Option<Arc<Vec<u8>>>>)->Result<(),String>{
 unsafe{
  CoInitializeEx(None,COINIT_MULTITHREADED).ok().map_err(|e|e.to_string())?;let _com=Com;
  MFStartup(MF_VERSION,MFSTARTUP_FULL).map_err(|e|e.to_string())?;let _mf=Mf;
  let path:Vec<u16>=file.as_os_str().encode_wide().chain([0]).collect();
  let idx=MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
  while !stop.load(Ordering::Relaxed){
   let mut attrs=None;MFCreateAttributes(&mut attrs,1).map_err(|e|e.to_string())?;let attrs=attrs.ok_or("MF attributes")?;
   attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING,1).map_err(|e|e.to_string())?;
   let r=MFCreateSourceReaderFromURL(PCWSTR(path.as_ptr()),&attrs).map_err(|e|e.to_string())?;
   r.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32,false).map_err(|e|e.to_string())?;
   r.SetStreamSelection(idx,true).map_err(|e|e.to_string())?;
   let ty=MFCreateMediaType().map_err(|e|e.to_string())?;
   ty.SetGUID(&MF_MT_MAJOR_TYPE,&MFMediaType_Video).map_err(|e|e.to_string())?;
   ty.SetGUID(&MF_MT_SUBTYPE,&MFVideoFormat_RGB32).map_err(|e|e.to_string())?;
   r.SetCurrentMediaType(idx,None,&ty).map_err(|e|e.to_string())?;
   let actual=r.GetCurrentMediaType(idx).map_err(|e|e.to_string())?;
   let size=actual.GetUINT64(&MF_MT_FRAME_SIZE).map_err(|e|e.to_string())?;
   if (size>>32) as usize!=W||size as u32 as usize!=H{return Err("Unexpected background frame size".into())}
   // RGB32 contiguous buffers are bottom-up unless the default stride says otherwise.
   let stride=actual.GetUINT32(&MF_MT_DEFAULT_STRIDE).map(|v|v as i32).unwrap_or(-(W as i32*4));
   let mut last_time:Option<i64>=None;let mut posted=Instant::now();
   loop{
    if stop.load(Ordering::Relaxed){return Ok(())}
    while !active.load(Ordering::Relaxed){if stop.load(Ordering::Relaxed){return Ok(())}thread::sleep(Duration::from_millis(80));last_time=None;}
    let mut flags=0;let mut ts=0;let mut sample=None;
    r.ReadSample(idx,0,None,Some(&mut flags),Some(&mut ts),Some(&mut sample)).map_err(|e|e.to_string())?;
    if flags&(MF_SOURCE_READERF_ENDOFSTREAM.0 as u32)!=0{break}
    if flags&(MF_SOURCE_READERF_ERROR.0 as u32)!=0{return Err("Media decoder error".into())}
    let Some(sample)=sample else{continue};
    let buffer=sample.ConvertToContiguousBuffer().map_err(|e|e.to_string())?;
    let frame=convert_buffer(&buffer,stride)?;
    if let Some(prev)=last_time{let delta=ts.saturating_sub(prev).clamp(0,1_000_000) as u64*100;let wait=Duration::from_nanos(delta);if let Some(remain)=wait.checked_sub(posted.elapsed()){thread::sleep(remain);}}
    if !active.load(Ordering::Relaxed){last_time=None;continue}
    if let Ok(mut current)=latest.lock(){*current=Some(Arc::new(frame));}
    posted=Instant::now();last_time=Some(ts);
   }
  }Ok(())
 }
}
unsafe fn convert_buffer(buffer:&IMFMediaBuffer,stride:i32)->Result<Vec<u8>,String>{
 // Prefer IMF2DBuffer's explicit top scanline and signed pitch; otherwise validate the contiguous byte extent.
 if let Ok(two)=buffer.cast::<IMF2DBuffer>(){
  let mut p=std::ptr::null_mut();let mut pitch=0;
  if two.Lock2D(&mut p,&mut pitch).is_ok(){
   let res=if p.is_null()||pitch.unsigned_abs()<(W*4) as u32{Err("Invalid video pitch".into())}else{Ok(convert_rows(p,pitch))};let _=two.Unlock2D();return res
  }
 }
 let mut p=std::ptr::null_mut();let mut len=0u32;
 buffer.Lock(&mut p,None,Some(&mut len)).map_err(|e|e.to_string())?;
 let pitch=stride.unsigned_abs() as usize;
 let result=if p.is_null()||pitch<W*4||pitch.checked_mul(H).is_none_or(|n|n>len as usize){Err("Invalid video buffer".into())}
 else{let first=if stride<0{p.add(pitch*(H-1))}else{p};Ok(convert_rows(first,stride))};
 let _=buffer.Unlock();result
}
unsafe fn convert_rows(first:*const u8,pitch:i32)->Vec<u8>{
 let fw=FRAME_W as usize;let mut dst=vec![0u8;fw*H*4];let offset=(W-fw)/2;
 for y in 0..H{let row=std::slice::from_raw_parts(first.offset(y as isize*pitch as isize),W*4);
  let bottom=((y as i32-280).max(0) as u32*245/250).min(245);
  for x in 0..fw{let left=((425i32-x as i32).max(0) as u32*174)/425;let a=255-((255-left)*(255-bottom)/255);let s=(x+offset)*4;let d=(y*fw+x)*4;
   for (c,bg) in [34u32,22,15].into_iter().enumerate(){dst[d+c]=((row[s+c] as u32*(255-a)+bg*a)/255) as u8;}dst[d+3]=255;
  }
 }dst
}
