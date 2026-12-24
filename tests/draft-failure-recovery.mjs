import {chromium,expect} from '@playwright/test';
import {createServer} from 'vite';
import {mkdir,writeFile} from 'node:fs/promises';
const server=await createServer({server:{port:1521,strictPort:true}});await server.listen();
const browser=await chromium.launch({channel:'msedge',headless:true});
const results=[];
try{
 for(const [module,label,button] of [['ideas','灵感记录',null],['knowledge','知识内化',null]]){
  const backend=new Map();let fail=true;let failures=0;
  const context=await browser.newContext({viewport:{width:400,height:900}});
  await context.exposeBinding('testInvoke',async(_,command,args)=>{
   if(command==='list_goals'||command==='list_tasks')return [];
   if(command==='get_settings')return {shortcut:'Control+Shift+Space',edge_enabled:true};
   if(command==='autostart_status')return false;
   if(command==='startup_error')return null;
   if(command==='list_ideas')return [];
   if(command==='get_reminder')return {enabled:false,time:'21:30'};
   if(command==='list_knowledge')return [];
   if(command==='get_draft')return backend.get(args.module)||null;
   if(command==='save_draft'){if(fail){failures++;throw new Error('测试模拟：数据库暂时不可写')}const saved={...args,updated_at:new Date().toISOString()};backend.set(args.module,saved);return saved;}
   if(command==='plugin:event|listen')return 1;
   return null;
  });
  await context.addInitScript(()=>{window.isTauri=true;window.__TAURI_INTERNALS__={invoke:(cmd,args)=>window.testInvoke(cmd,args),transformCallback:()=>1,unregisterCallback:()=>{}};window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:()=>{}};});
  const page=await context.newPage();
  const open=async()=>{await page.getByRole('navigation').getByRole('button',{name:new RegExp(label)}).click();if(button)await page.getByRole('button',{name:button,exact:true}).click();};
  const editor=()=>module==='ideas'?page.getByRole('textbox',{name:'灵感内容'}):page.locator(module==='knowledge'?'#knowledge-content':'#draft-content');
  await page.goto('http://127.0.0.1:1521');await open();
  await expect(editor()).toBeEnabled();
  let text=`${module} 保存失败后的恢复内容 2026`;
  await editor().fill(text);
  await expect(page.getByRole('status').filter({hasText:/保存未完成/})).toBeVisible();
  expect(backend.has(module)).toBe(false);
  expect(JSON.parse(await page.evaluate(k=>localStorage.getItem(k),`partner.pending.${module}`)).content).toBe(text);
  await page.reload();await open();
  await expect(editor()).toHaveValue(text);
  await expect(page.getByRole('status').filter({hasText:/保存未完成/})).toBeVisible();
  fail=false;
  if(module==='knowledge'||module==='ideas'){text+='!';await editor().fill(text);}else await page.getByRole('button',{name:module==='ideas'?'记下灵感':'保存草稿 / 重试',exact:true}).click();
  await expect(page.getByRole('status').filter({hasText:'草稿已保存'})).toBeVisible();
  expect(backend.get(module).content).toBe(text);
  expect(await page.evaluate(k=>localStorage.getItem(k),`partner.pending.${module}`)).toBeNull();
  await page.reload();await open();await expect(editor()).toHaveValue(text);
  await mkdir('docs/screenshots/draft-failure-recovery',{recursive:true});
  await page.screenshot({path:`docs/screenshots/draft-failure-recovery/${module}.png`,fullPage:true});
  results.push({module,failedSaveAttempts:failures,recoveredAfterReload:true,retrySaved:true,cacheCleared:true,reopenedFromBackend:true});
  await context.close();
 }
 await writeFile('docs/screenshots/draft-failure-recovery/results.json',JSON.stringify(results,null,2));
 console.log(JSON.stringify(results,null,2));
}finally{await browser.close();await server.close();}
