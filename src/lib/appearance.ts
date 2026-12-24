import {call} from './ipc';import {isTauri} from '@tauri-apps/api/core';
export type Appearance={theme:'dark'|'light'|'system';material:'auto'|'solid'|'glass'};
export const defaults:Appearance={theme:'dark',material:'auto'};
export function readAppearance():Appearance{try{return {...defaults,...JSON.parse(localStorage.getItem('partner.appearance')||'{}')}}catch{return defaults}}
export function applyAppearance(value=readAppearance(),nativeMaterial?:string){const root=document.documentElement;root.dataset.theme=value.theme==='system'?(matchMedia('(prefers-color-scheme:light)').matches?'light':'dark'):value.theme;root.dataset.material=value.material==='auto'?(!nativeMaterial||nativeMaterial.includes('实色')?'solid':'glass'):value.material;}
export async function loadAppearance(){if(!isTauri())return;try{const [saved,status]=await Promise.all([call<Appearance|null>('get_appearance'),call<{material:string}>('desktop_status')]);const value=saved||readAppearance();localStorage.setItem('partner.appearance',JSON.stringify(value));applyAppearance(value,status.material);window.dispatchEvent(new Event('partner-appearance'))}catch{applyAppearance()}}
matchMedia('(prefers-color-scheme:light)').addEventListener('change',()=>applyAppearance());
