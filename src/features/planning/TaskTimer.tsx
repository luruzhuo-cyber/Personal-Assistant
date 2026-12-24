import {Icon} from '../../components/Icon';
import {Toast} from '../../components/Toast';
import {useEffect,useState} from 'react';import {isTauri} from '@tauri-apps/api/core';import {call} from '../../lib/ipc';
type Timer={task_id:string;elapsed_seconds:number;running_since:number|null};
export function TaskTimer({id,completed}:{id:string;completed:boolean}){const [timer,setTimer]=useState<Timer>({task_id:id,elapsed_seconds:0,running_since:null}),[now,setNow]=useState(Date.now()),[busy,setBusy]=useState(false),[message,setMessage]=useState('');
 useEffect(()=>{let active=true;const refresh=()=>{if(isTauri())void call<Timer[]>('list_timers').then(items=>{if(active)setTimer(items.find(t=>t.task_id===id)||{task_id:id,elapsed_seconds:0,running_since:null})}).catch(e=>setMessage(String(e)))};refresh();window.addEventListener('partner-timer-changed',refresh);const clock=setInterval(()=>setNow(Date.now()),1000);return()=>{active=false;clearInterval(clock);window.removeEventListener('partner-timer-changed',refresh)}},[id,completed]);
 async function toggle(){setBusy(true);try{setTimer(await call<Timer>('change_timer',{id,running:timer.running_since===null}));setMessage('');window.dispatchEvent(new Event('partner-timer-changed'))}catch(e){setMessage(String(e))}finally{setBusy(false)}}
 const seconds=Math.max(0,timer.elapsed_seconds+(timer.running_since===null?0:Math.floor(now/1000)-timer.running_since));const display=[Math.floor(seconds/3600),Math.floor(seconds/60)%60,seconds%60].map(v=>String(v).padStart(2,'0')).join(':');
 const running=timer.running_since!==null;
 return <><button className={`task-timer-toggle ${running?'timer-running':''}`} aria-label={running?'暂停计时':seconds>0?'继续计时':'开始计时'} title={running?'暂停计时':'开始计时'} disabled={busy||completed} onClick={()=>void toggle()}><Icon name={running?'pause':'play'}/></button>{(running||seconds>0)&&<div className="task-time"><button aria-label={running?'暂停累计计时':'继续累计计时'} disabled={busy||completed} onClick={()=>void toggle()}><Icon name={running?'pause':'play'}/></button><time aria-label="累计用时">{display}</time></div>}<Toast text={message}/></>
}
