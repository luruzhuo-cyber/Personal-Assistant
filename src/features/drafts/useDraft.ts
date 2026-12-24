import {useEffect,useRef,useState} from 'react';
import {isTauri} from '@tauri-apps/api/core';
import {call} from '../../lib/ipc';
import {drafts,type DraftModule} from '../../lib/drafts';
export function useDraft(module:DraftModule){
 const [value,setValue]=useState({title:'',content:''}),[ready,setReady]=useState(!isTauri()),[status,setStatus]=useState('');
 const latest=useRef(value),dirty=useRef(false),generation=useRef(0);
 const key=`partner.pending.${module}`;
 const protect=(editing:boolean)=>{if(isTauri())void call('set_editing',{editing}).catch(()=>{});};
 async function save(){if(!isTauri())return;const snapshot=latest.current;const version=++generation.current;try{await drafts.save(module,snapshot.title,snapshot.content);if(version===generation.current){dirty.current=false;localStorage.removeItem(key);setStatus('草稿已保存');protect(false)}}catch(e){setStatus(`保存未完成，请重试：${String(e)}`)}}
 useEffect(()=>{if(!isTauri())return;let active=true;void drafts.get(module).then(saved=>{if(!active)return;let text=saved?{title:saved.title,content:saved.content}:{title:'',content:''};try{const cached=JSON.parse(localStorage.getItem(key)||'null');if(cached&&typeof cached.title==='string'&&typeof cached.content==='string'){text=cached;dirty.current=true;}}catch{}latest.current=text;setValue(text);setReady(true);setStatus(saved?'已恢复上次草稿':'');}).catch(e=>setStatus(`读取失败，请重新打开模块：${String(e)}`));return()=>{active=false;generation.current++;protect(false);if(dirty.current){const snapshot=latest.current;void drafts.save(module,snapshot.title,snapshot.content).catch(()=>{});}}},[module]);
 useEffect(()=>{if(!ready||!dirty.current)return;const timer=setTimeout(()=>void save(),500);return()=>clearTimeout(timer)},[value,ready]);
 function change(next:typeof value){latest.current=next;dirty.current=true;generation.current++;setValue(next);try{localStorage.setItem(key,JSON.stringify(next))}catch{}setStatus('正在保存…');protect(true)}
 return {value,ready,status,change,save};
}
