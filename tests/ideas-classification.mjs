import {chromium,expect} from '@playwright/test';
import {createServer} from 'vite';
import {mkdir} from 'node:fs/promises';
const server=await createServer({server:{port:1528,strictPort:true}});await server.listen();
const browser=await chromium.launch({channel:'msedge',headless:true});
try {
const context=await browser.newContext({viewport:{width:400,height:850},timezoneId:'Asia/Shanghai'});
let ideas=[{id:'one',content:'开发产品的时候，可以用两个工作空间，一个负责功能设计，一个负责UI设计',source_url:null,status:'inbox',created_at:'2026-12-13 10:14:00',category_id:null}],categories=[],draft=null,conversions=0;
await context.exposeBinding('testInvoke',(_,cmd,a)=>{switch(cmd){
case 'plugin:event|listen':return 1;
case 'get_settings':return {shortcut:'Control+Shift+Space',edge_enabled:true};
case 'list_tasks':case 'list_goals':case 'list_timers':return [];
case 'get_draft':return draft;
case 'save_draft':draft=a;return a;
case 'list_ideas':return ideas.filter(i=>a.status==='all'||i.status===a.status);
case 'list_idea_categories':return categories;
case 'create_idea_category':{const c={id:`cat${categories.length}`,name:a.name};categories.push(c);return c;}
case 'assign_idea_category':{const i=ideas.find(i=>i.id===a.id);i.category_id=a.categoryId;i.status=a.categoryId?'archived':'inbox';return null;}
case 'delete_idea_category':categories=categories.filter(c=>c.id!==a.id);return null;
case 'convert_idea':ideas[0].status='converted';return `task${++conversions}`;
case 'save_idea':ideas[0].content=a.content;return ideas[0].id;
default:return null;
}});
await context.addInitScript(()=>{window.isTauri=true;window.__TAURI_INTERNALS__={invoke:(c,a)=>window.testInvoke(c,a),transformCallback:()=>1,unregisterCallback:()=>{}};window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:()=>{}}});
const page=await context.newPage();const errors=[];page.on('pageerror',e=>errors.push(String(e)));
await page.goto('http://127.0.0.1:1528');await page.getByRole('navigation').getByRole('button',{name:'灵感记录',exact:true}).click();
await page.getByLabel('灵感内容').fill('聚焦边框检查');await page.evaluate(()=>document.fonts.ready);
expect(await page.getByLabel('灵感内容').evaluate(e=>getComputedStyle(e).outlineStyle)).toBe('none');
const composer=await page.locator('.idea-composer').boundingBox(),input=await page.getByLabel('灵感内容').boundingBox();expect(input.y).toBeGreaterThan(composer.y);expect(input.x).toBeGreaterThan(composer.x);
await mkdir('docs/screenshots/ideas-fixes',{recursive:true});await page.screenshot({path:'docs/screenshots/ideas-fixes/focus-contained.png'});
await page.getByLabel('清空输入').click();await expect(page.getByLabel('灵感内容')).toHaveValue('');
await page.locator('.idea-more summary').click();await page.getByRole('button',{name:'编辑',exact:true}).click();await expect(page.getByLabel('灵感内容')).toHaveValue(ideas[0].content);await expect(page.getByLabel('清空输入')).toBeVisible();
await page.screenshot({path:'docs/screenshots/ideas-fixes/edit-clear.png'});await page.getByLabel('清空输入').click();await expect(page.getByLabel('灵感内容')).toHaveValue('');expect(ideas).toHaveLength(1);
await page.locator('.idea-more summary').click();await page.getByRole('button',{name:'标为已分类',exact:true}).click();await page.getByLabel('新分类名称').fill('产品设计');await page.getByRole('button',{name:'创建并归类'}).click();
await page.getByRole('button',{name:'已分类',exact:true}).click();await expect(page.locator('[data-idea-id]')).toHaveCount(0);await expect(page.getByLabel('打开分类 产品设计')).toBeVisible();await page.screenshot({path:'docs/screenshots/ideas-fixes/category-directory.png'});await page.getByLabel('打开分类 产品设计').click();await expect(page.locator('.idea-category')).toHaveText('产品设计');await page.getByLabel('返回分类').click();await expect(page.locator('[data-idea-id]')).toHaveCount(0);await page.getByLabel('打开分类 产品设计').click();
await page.reload();await page.getByRole('navigation').getByRole('button',{name:'灵感记录',exact:true}).click();await expect(page.locator('.idea-category')).toHaveText('产品设计');
await page.locator('.idea-more summary').click();await page.getByRole('button',{name:'修改分类'}).click();await page.screenshot({path:'docs/screenshots/ideas-fixes/categories.png'});await page.getByLabel('关闭分类').click();
await page.locator('.idea-more summary').click();await page.getByRole('button',{name:'转为任务',exact:true}).click();await page.getByRole('button',{name:'已完成',exact:true}).click();await page.locator('.idea-more summary').click();
for(const name of ['编辑','修改分类','移回未分类','转为任务','转知识草稿','删除'])await expect(page.getByRole('button',{name,exact:true})).toBeVisible();
await page.screenshot({path:'docs/screenshots/ideas-fixes/converted-full-menu.png'});await page.getByRole('button',{name:'转为任务',exact:true}).click();expect(conversions).toBe(2);expect(ideas).toHaveLength(1);
for(const width of [360,420]){await page.setViewportSize({width,height:640});await expect(page.locator('.idea-composer')).toBeVisible();expect(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth)).toBe(false);}
expect(errors).toEqual([]);console.log('PASS: contained focus; edit/clear preserves record; custom category and reload; full converted menu; repeated conversion; 360/420 overflow checks');
await context.close();
}finally{await browser.close();await server.close();}
