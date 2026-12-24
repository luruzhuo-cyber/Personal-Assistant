import {ToolsDock} from '../features/tools/ToolsDock';
import {AppearanceSettings} from '../features/settings/AppearanceSettings';
import {loadAppearance} from '../lib/appearance';
import {PanelShell} from '../components/PanelShell';
import {Icon} from '../components/Icon';
import {GoalsView,TasksView,IdeasView,KnowledgeView} from '../features/reference/ModuleViews';
import {DataSettings} from '../features/settings/DataSettings';
import {useEffect,useLayoutEffect,useRef,useState} from 'react';
import {listen} from '@tauri-apps/api/event';
import {isTauri} from '@tauri-apps/api/core';
import {call,type Settings} from '../lib/ipc';
export function App(){
 const [settings,setSettings]=useState<Settings>({shortcut:'Control+Shift+Space',edge_enabled:true});
 const [pinned,setPinned]=useState(false),[autostart,setAutostart]=useState(false),[message,setMessage]=useState(''),[busy,setBusy]=useState(false);
 const [reminderDue,setReminderDue]=useState(false);
 const [tab,setTab]=useState('每日任务');
 const currentTab=useRef(tab);currentTab.current=tab;
 function changeTab(name:string){const panel=document.querySelector<HTMLElement>('.panel');if(panel)sessionStorage.setItem(`partner.scroll.${currentTab.current}`,String(panel.scrollTop));setTab(name)}
 useLayoutEffect(()=>{const panel=document.querySelector<HTMLElement>('.panel'),content=document.querySelector<HTMLElement>('.module-content');if(!panel||!content)return;const target=Number(sessionStorage.getItem(`partner.scroll.${tab}`)||0);let finished=false;const restore=()=>{if(finished)return;panel.scrollTop=target;if(panel.scrollHeight-panel.clientHeight>=target){finished=true;observer.disconnect()}};const observer=new ResizeObserver(restore);observer.observe(content);restore();const stop=()=>{finished=true;observer.disconnect()};panel.addEventListener('wheel',stop,{passive:true});const timeout=setTimeout(stop,1500);return()=>{clearTimeout(timeout);observer.disconnect();panel.removeEventListener('wheel',stop)}},[tab]);
 const report=(e:unknown)=>setMessage(String(e));
 useEffect(()=>{
  if(!isTauri())return;
  void loadAppearance();
  void call<Settings>('get_settings').then(setSettings).catch(report);
  void call<boolean>('autostart_status').then(setAutostart).catch(report);
  void call<string|null>('startup_error').then(e=>{if(e)setMessage(e)}).catch(report);
  const alertSubscription=listen('knowledge-reminder',()=>setReminderDue(true));
  const subscription=listen('open-settings',()=>changeTab('交互设置'));
  return ()=>{void subscription.then(off=>off());void alertSubscription.then(off=>off());};
 },[]);
 useEffect(()=>{const handler=(e:KeyboardEvent)=>{if(e.ctrlKey&&['1','2','3','4'].includes(e.key)){e.preventDefault();document.querySelectorAll<HTMLButtonElement>('nav[aria-label="工作模块"] button')[Number(e.key)-1]?.click();return;}if(e.ctrlKey&&e.key===','){e.preventDefault();document.querySelector<HTMLButtonElement>('button[aria-label="交互设置"]')?.click();return;}if(e.key==='Escape'){const form=document.activeElement?.closest('form');const close=form&&Array.from(form.querySelectorAll<HTMLButtonElement>('button')).find(b=>['收起草稿','收起编辑草稿','关闭记录编辑'].includes(b.getAttribute('aria-label')||b.textContent||''));if(close){close.click();e.preventDefault();return;}const opened=document.querySelectorAll('details[open]');if(opened.length){opened.forEach(el=>el.removeAttribute('open'));e.preventDefault();return;}if(isTauri())void call('hide_panel').catch(report)}};window.addEventListener('keydown',handler);return ()=>window.removeEventListener('keydown',handler)},[]);
 useEffect(()=>{const dismiss=(event:PointerEvent)=>{document.querySelectorAll('details[open]').forEach(el=>{if(!el.contains(event.target as Node))el.removeAttribute('open')})};document.addEventListener('pointerdown',dismiss);return()=>document.removeEventListener('pointerdown',dismiss)},[]);
 async function save(){setBusy(true);try{await call('save_settings',{settings});setMessage('设置已保存，试着隐藏侧栏并重新呼出。')}catch(e){report(e)}finally{setBusy(false)}}
 async function pin(){if(!isTauri()){setPinned(!pinned);return;}try{await call('set_pinned',{pinned:!pinned});setPinned(!pinned)}catch(e){report(e)}}
 async function startup(){try{await call('set_autostart',{enabled:!autostart});setAutostart(!autostart);setMessage('开机自启设置已更新')}catch(e){report(e)}}
 return <PanelShell module={tab}>
  <header className="masthead"><div className="brand"><span>p.</span><strong>Partner</strong></div><div className="window-actions"><button aria-label="交互设置" title="设置" onClick={()=>changeTab('交互设置')}><Icon name="settings"/></button><button aria-label="固定侧栏" title="固定侧栏" aria-pressed={pinned} onClick={()=>void pin()}><Icon name="pin"/></button><button aria-label="隐藏侧栏" title="缩小侧栏" onClick={()=>{if(isTauri())void call('hide_panel').catch(report)}}><Icon name="minus"/></button></div></header>
  <nav aria-label="工作模块" onKeyDown={e=>{const buttons=Array.from(e.currentTarget.querySelectorAll<HTMLButtonElement>('button'));const i=buttons.indexOf(e.target as HTMLButtonElement);let n=i;if(e.key==='ArrowRight')n=(i+1)%4;else if(e.key==='ArrowLeft')n=(i+3)%4;else if(e.key==='Home')n=0;else if(e.key==='End')n=3;else return;e.preventDefault();buttons[n]?.focus();buttons[n]?.click()}}>{(['长期规划','每日任务','灵感记录','知识内化'] as const).map((name,i)=><button key={name} aria-label={name} onClick={()=>changeTab(name)} aria-pressed={tab===name}><Icon name={(['calendar','tasks','zap','layers'] as const)[i]}/><span>{['规划','任务','灵感','内化'][i]}</span></button>)}</nav>
  {reminderDue&&<aside className="reminder-banner"><p>留几分钟，记录今天真正掌握的知识。</p><button onClick={()=>{changeTab('知识内化');setReminderDue(false)}}>开始记录</button><button onClick={()=>void call('snooze_reminder').then(()=>setReminderDue(false)).catch(report)}>10 分钟后提醒</button></aside>}
  <section className={`module-content ${tab==='交互设置'?'settings-content':''}`} aria-label={tab}>
   {tab==='长期规划'&&<GoalsView/>}{tab==='每日任务'&&<TasksView/>}{tab==='灵感记录'&&<IdeasView/>}{tab==='知识内化'&&<KnowledgeView/>}
   {tab==='交互设置'&&<><h1>交互设置</h1>   <label htmlFor="shortcut">全局快捷键</label><input id="shortcut" value={settings.shortcut} spellCheck={false} onChange={e=>setSettings({...settings,shortcut:e.target.value})}/><small>Windows：Control+Shift+Space<br/>macOS：Command+Shift+Space</small>
   <label className="toggle"><span>右侧边缘呼出<small>停留 0.3 秒，让侧栏出现</small></span><input type="checkbox" checked={settings.edge_enabled} onChange={e=>setSettings({...settings,edge_enabled:e.target.checked})}/></label>
   <label className="toggle"><span>开机自启<small>登录后，在托盘中等你</small></span><input type="checkbox" checked={autostart} onChange={()=>void startup()}/></label>
   <button className="primary" disabled={busy} onClick={()=>void save()}>{busy?'正在保存…':'保存交互设置'}</button>
   <AppearanceSettings/><DataSettings/><p className="message" role="status">{message}</p></>}
  </section>
  <footer><span className="dot"/>本地工作空间<ToolsDock/><button onClick={()=>{if(isTauri())void call('hide_panel').catch(report)}}><kbd>Esc</kbd> 隐藏</button></footer>
 </PanelShell>
}
