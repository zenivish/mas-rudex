import { invoke } from '@tauri-apps/api/core';

type Status={enabled:boolean;locked:boolean;warning:string|null};
export const gate=$state({enabled:false,locked:true,ready:false,warning:''});
let last=0;
let timer:ReturnType<typeof setTimeout>;

export async function access(action:'status'|'enable'|'disable'|'change'|'unlock'|'lock',password='',new_password=''){
  if(action==='lock')gate.locked=true;
  const result=await invoke<Status>('app_lock',{request:{action,password,new_password}});
  gate.enabled=result.enabled;
  gate.locked=result.locked;
  gate.warning=result.warning??'';
  gate.ready=true;
  if(document.hidden&&gate.enabled&&!gate.locked){lockNow();return;}
  clearTimeout(timer);
  if(gate.enabled&&!gate.locked){
    last=Date.now();
    timer=setTimeout(lockNow,300000);
  }
}

export function lockNow(){
  if(gate.enabled&&!gate.locked)void access('lock').catch(()=>{gate.locked=true});
}

export function activity(event:Event){
  if(!event.isTrusted||!gate.enabled||gate.locked)return;
  const now=Date.now();
  if(now-last>=300000)return lockNow();
  if(now-last<15000)return;
  last=now;
  clearTimeout(timer);
  timer=setTimeout(lockNow,300000);
  void invoke<Status>('app_lock',{request:{action:'touch'}}).then(s=>{if(s.locked)lockNow()}).catch(lockNow);
}
