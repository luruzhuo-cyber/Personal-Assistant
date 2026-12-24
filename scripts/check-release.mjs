import {readFileSync} from 'node:fs';
const pkg=JSON.parse(readFileSync('package.json','utf8'));
const config=JSON.parse(readFileSync('src-tauri/tauri.conf.json','utf8'));
const cargo=readFileSync('src-tauri/Cargo.toml','utf8').match(/^version\s*=\s*"([^"]+)"/m)?.[1];
if(pkg.version!==config.version||pkg.version!==cargo)throw Error('版本号不一致');
const tag=process.env.GITHUB_REF_NAME;
if(process.env.GITHUB_REF_TYPE==='tag'&&tag!==`v${pkg.version}`)throw Error('标签与版本号不一致');
console.log(`PASS: release version ${pkg.version}`);
