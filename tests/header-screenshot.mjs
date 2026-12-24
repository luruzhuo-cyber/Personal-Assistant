import { chromium } from '@playwright/test';
import {createServer} from 'vite';
import {mkdir,writeFile} from 'node:fs/promises';
const server=await createServer({server:{port:1520,strictPort:true}});await server.listen();
const browser=await chromium.launch({channel:'msedge',headless:true});
try{
 const page=await browser.newPage({viewport:{width:400,height:800},deviceScaleFactor:2.2175});
 await page.clock.install({time:new Date('2026-12-11T10:00:00+08:00')});
 await page.goto('http://127.0.0.1:1520');await page.evaluate(()=>document.fonts.ready);
 await mkdir('docs/screenshots/header-three-buttons',{recursive:true});
 const actions=await page.locator('.window-actions button').evaluateAll(nodes=>nodes.map(n=>n.getAttribute('aria-label')));
 if(JSON.stringify(actions)!==JSON.stringify(['交互设置','固定侧栏','隐藏侧栏']))throw new Error('Unexpected button order');
 const results=[];
 for(const [name,slug] of [['长期规划','goals'],['每日任务','tasks'],['灵感记录','ideas'],['知识内化','knowledge']]){
  await page.getByRole('navigation').getByRole('button',{name:new RegExp(name)}).click();
  await page.getByRole('heading',{name,exact:true}).waitFor();
  await page.screenshot({path:`docs/screenshots/header-three-buttons/${slug}.png`});
  results.push({module:name,navButtons:await page.getByRole('navigation').getByRole('button').count(),heading:await page.getByRole('heading',{name,exact:true}).boundingBox(),horizontalOverflow:await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),footer:await page.locator('footer').boundingBox()});
 }
 await writeFile('docs/screenshots/header-three-buttons/checks.json',JSON.stringify(results,null,2));
 console.log(JSON.stringify(results,null,2));
}finally{await browser.close();await server.close();}
