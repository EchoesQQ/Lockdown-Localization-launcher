"use strict";
const repo="EchoesQQ/Lockdown-Localization-launcher";
const root="https://raw.githubusercontent.com/"+repo+"/main/";
async function request(url){
 const controller=new AbortController();
 const timeout=setTimeout(()=>controller.abort(),9000);
 try{const response=await fetch(url,{signal:controller.signal,cache:"no-cache"});if(!response.ok)throw Error(response.status);return await response.json();}
 finally{clearTimeout(timeout);}
}
async function packages(region,path){
 try{
 const manifest=await request(root+path);
 if(!Array.isArray(manifest.packages))return;
 for(const pack of manifest.packages){
  if(!["ru","uk","pl"].includes(pack.language)||typeof pack.version!=="string")continue;
  const slot=document.querySelector('[data-region="'+region+'"] [data-lang="'+pack.language+'"] small');
  if(slot){const version=pack.version.match(/^([0-9.]+).*?(-r[0-9]+)$/);slot.textContent=version?version[1]+version[2]:pack.version;}
 }
 }catch{/* language links remain usable offline */}
}
async function release(){
 try{
  const latest=await request("https://api.github.com/repos/"+repo+"/releases/latest");
  const asset=Array.isArray(latest.assets)&&latest.assets.find(a=>a.name==="Lockdown_Localization.exe"&&typeof a.browser_download_url==="string"&&a.browser_download_url.startsWith("https://github.com/"+repo+"/releases/download/"));
  if(!asset)return;
  for(const a of document.querySelectorAll("a.download"))a.href=asset.browser_download_url;
  if(typeof latest.tag_name==="string"&&Number.isFinite(asset.size))
   document.getElementById("release-info").textContent=latest.tag_name+" · "+(asset.size/1e6).toFixed(2).replace(".",",")+" МБ";
 }catch{/* fallback links open GitHub's latest release */}
}
release();packages("global","manifest.json");packages("sea","SEA/manifest.json");
