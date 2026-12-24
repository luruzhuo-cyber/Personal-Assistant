import {invoke,isTauri} from '@tauri-apps/api/core';
export interface Settings {shortcut:string;edge_enabled:boolean}
export function call<T>(name:string,args?:Record<string,unknown>):Promise<T>{
 if(!isTauri())return Promise.reject(new Error('请通过 npm run tauri dev 启动桌面窗口。'));
 return invoke<T>(name,args);
}
