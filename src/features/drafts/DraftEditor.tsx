import {useEffect,useRef,useState} from 'react';
import {call} from '../../lib/ipc';
type Draft={module:string;title:string;content:string;updated_at:string};
type Text={title:string;content:string};
const key=(module:string)=>`partner.pending.${module}`;
export function DraftEditor({module}:{module:string}){
 const [text,setText]=useState<Text>({title:'',content:''});
 const [ready,setReady]=useState(false),[status,setStatus]=useState('正在读取草稿…');
 const focused=useRef(false);
 const protect=(editing:boolean)=>{void call('set_editing',{editing}).catch(()=>{});};
 const latest=useRef<Text>({title:'',content:''}),dirty=useRef(false),sequence=useRef(0);
 async function persist(value:Text){
  const version=++sequence.current;
  try{
   await call<Draft>('save_draft',{module,...value});
   if(version===sequence.current && latest.current.title===value.title && latest.current.content===value.content){
    dirty.current=false;protect(focused.current);
    try{localStorage.removeItem(key(module));}catch{}
    setStatus('草稿已保存');
   }
  }catch(e){if(version===sequence.current)setStatus(`保存未完成，文字已保留在编辑器，请点击重试。${String(e)}`)}
 }
 useEffect(()=>{
  let active=true;
  void call<Draft|null>('get_draft',{module}).then(saved=>{
   if(!active)return;
   let value:Text=saved?{title:saved.title,content:saved.content}:{title:'',content:''};
   let recovered=false;
   try{const raw=localStorage.getItem(key(module));if(raw){const cached=JSON.parse(raw);if(typeof cached.title==='string' && typeof cached.content==='string'){value=cached;recovered=true;}}}catch{}
   latest.current=value;dirty.current=recovered;setText(value);setReady(true);setStatus(recovered?'已找回未保存内容，正在保存…':saved?'已恢复上次草稿':'写下想法，草稿会自动保存');
  }).catch(e=>{if(active)setStatus(`读取未完成，请重新打开模块。${String(e)}`)});
  return ()=>{active=false;focused.current=false;sequence.current++;protect(false);if(dirty.current)void call('save_draft',{module,...latest.current}).then(()=>{try{const current=localStorage.getItem(key(module));if(current===JSON.stringify(latest.current))localStorage.removeItem(key(module));}catch{}}).catch(()=>{});};
 },[module]);
 useEffect(()=>{if(!ready||!dirty.current)return;const timer=setTimeout(()=>void persist(text),500);return ()=>clearTimeout(timer)},[text,ready]);
 function change(value:Text){latest.current=value;dirty.current=true;protect(true);sequence.current++;setText(value);try{localStorage.setItem(key(module),JSON.stringify(value));setStatus('正在保存…')}catch{setStatus('正在保存到数据库…')}}
 return <div className="draft-editor" onFocusCapture={()=>{focused.current=true;protect(true)}} onBlurCapture={e=>{if(!e.currentTarget.contains(e.relatedTarget as Node|null)){focused.current=false;protect(dirty.current)}}}><label htmlFor="draft-title">草稿标题</label><input id="draft-title" disabled={!ready} value={text.title} maxLength={200} placeholder="给这段思考起个名字" onChange={e=>change({...text,title:e.target.value})}/><label htmlFor="draft-content">内容</label><textarea id="draft-content" disabled={!ready} value={text.content} maxLength={100000} placeholder="从一句话开始…" onChange={e=>change({...text,content:e.target.value})}/><div className="draft-status" role="status">{status}</div><button className="secondary" disabled={!ready} onClick={()=>void persist(latest.current)}>保存草稿 / 重试</button></div>
}
