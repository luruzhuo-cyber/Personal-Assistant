import {useEffect,useState} from 'react';
import {isTauri} from '@tauri-apps/api/core';
import {call} from '../../lib/ipc';
export function useFormDraft<T extends {title:string}>(name:string){
 const key=`partner.form.${name}`,visibility=`partner.form.visibility.${name}`;
 function cached():T|null{try{const value=JSON.parse(localStorage.getItem(key)||'null');return value&&typeof value.title==='string'?value:null}catch{return null}}
 // A stored draft is not an instruction to reopen its editor.
 const [form,setForm]=useState<T|null>(()=>localStorage.getItem(visibility)==='open'?cached():null);
 useEffect(()=>{if(isTauri())void call('set_editing',{editing:form!==null}).catch(()=>{});return()=>{if(isTauri())void call('set_editing',{editing:false}).catch(()=>{})}},[form!==null]);
 function update(value:T){localStorage.setItem(key,JSON.stringify(value));localStorage.setItem(visibility,'open');setForm(value)}
 function clear(){localStorage.removeItem(key);localStorage.removeItem(visibility);setForm(null)}
 function open(value:T){update(cached()||value)}
 function close(){localStorage.setItem(visibility,'closed');setForm(null)}
 return {form,update,open,clear,close};
}
