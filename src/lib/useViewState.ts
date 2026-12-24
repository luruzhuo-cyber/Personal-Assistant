import {useEffect,useState,type SetStateAction,type Dispatch} from 'react';
// View preferences live for this application session; business drafts remain durable.
export function useViewState<T>(name:string,initial:T|(()=>T)):[T,Dispatch<SetStateAction<T>>]{
 const key=`partner.view.${name}`;
 const [value,setValue]=useState<T>(()=>{const fallback=typeof initial==='function'?(initial as ()=>T)():initial;try{const stored=sessionStorage.getItem(key);if(stored!==null){const parsed=JSON.parse(stored);if(fallback===null?(parsed===null||typeof parsed==='string'):parsed!==null&&typeof parsed===typeof fallback)return parsed as T}}catch{}return fallback});
 useEffect(()=>{try{sessionStorage.setItem(key,JSON.stringify(value))}catch{}},[key,value]);
 return [value,setValue];
}
