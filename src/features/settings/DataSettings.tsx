import {SelectiveRestore} from './SelectiveRestore';
import {useEffect,useState} from 'react';
import {call} from '../../lib/ipc';
type Status={database_path:string;backup_directory:string;schema_version:number};
type Backup={name:string;bytes:number};
export function DataSettings(){
 const [desktop,setDesktop]=useState<{material:string;monitors:number}|null>(null);
 const [status,setStatus]=useState<Status|null>(null),[files,setFiles]=useState<Backup[]>([]),[message,setMessage]=useState(''),[selected,setSelected]=useState(''),[confirm,setConfirm]=useState(false),[busy,setBusy]=useState(false);
 async function refresh(){const [info,list]=await Promise.all([call<Status>('data_status'),call<Backup[]>('list_backups')]);setStatus(info);setFiles(list)}
 useEffect(()=>{void call<{material:string;monitors:number}>('desktop_status').then(setDesktop).catch(()=>{});void refresh().catch(e=>setMessage(String(e)))},[]);
 async function backup(){setBusy(true);try{const name=await call<string>('create_backup');await refresh();setMessage(`备份已创建：${name}`)}catch(e){setMessage(String(e))}finally{setBusy(false)}}
 async function restore(){setBusy(true);try{await call('restore_backup',{name:selected});for(const module of ['goals','tasks','ideas','knowledge']){try{localStorage.removeItem(`partner.pending.${module}`)}catch{}}for(const k of Object.keys(localStorage)){if(k.startsWith('partner.review.pending.')||k==='partner.form.time-entry')localStorage.removeItem(k)}window.location.reload()}catch(e){setMessage(String(e));setBusy(false);setConfirm(false)}}
 return <section className="data-settings"><h2>数据与恢复</h2>{desktop&&<p className="data-hint">窗口材质：{desktop.material} · 显示器：{desktop.monitors}</p>}<p className="data-hint">设置和各模块草稿保存在本机，随时创建一份完整备份。</p>{status&&<details><summary>存储位置 · 数据版本 {status.schema_version}</summary><p>数据库</p><code>{status.database_path}</code><p>备份目录</p><code>{status.backup_directory}</code></details>}
 <div className="export-actions">{[["json","导出 JSON"],["md","导出 Markdown"]].map(([format,label])=><button key={format} className="secondary" disabled={busy} onClick={async()=>{setBusy(true);try{const path=await call<string>("export_data",{format});setMessage(`已导出：${path}`)}catch(e){setMessage(String(e))}finally{setBusy(false)}}}>{label}</button>)}</div><button className="secondary" disabled={busy} onClick={()=>void backup()}>创建备份</button>
 <label htmlFor="backup-file">恢复已有备份</label><select id="backup-file" value={selected} disabled={busy} onChange={e=>{setSelected(e.target.value);setConfirm(false)}}><option value="">选择备份</option>{files.map(f=><option key={f.name} value={f.name}>{f.name} · {Math.ceil(f.bytes/1024)} KB</option>)}</select>
 {selected&&<SelectiveRestore key={selected} backup={selected}/>}
 {confirm?<div className="restore-confirm"><p>恢复后使用所选备份中的设置与草稿。当前数据会先自动备份。</p><button disabled={busy} onClick={()=>void restore()}>确认恢复</button><button disabled={busy} onClick={()=>setConfirm(false)}>取消</button></div>:<button className="secondary" disabled={busy||!selected} onClick={()=>setConfirm(true)}>整库恢复所选备份</button>}
 <details className="font-info"><summary>HarmonyOS Sans SC 字体与许可</summary><p>Partner 使用 HarmonyOS Sans SC 字体，Copyright 2021 Huawei Device Co., Ltd.</p><a href="/fonts/harmony/LICENSE.txt" target="_blank" rel="noreferrer">HarmonyOS Sans 字体许可</a><p>Inter、JetBrains Mono、Playfair Display、STIX Two Math 随应用提供。</p>{[["inter","Inter"],["jetbrains-mono","JetBrains Mono"],["playfair-display","Playfair Display"],["stix-two-math","STIX Two Math"]].map(([file,name])=><p key={file}><a href={`/fonts/licenses/${file}.txt`} target="_blank" rel="noreferrer">{name} 字体许可</a></p>)}</details><p role="status" className="message">{message}</p></section>
}


