use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub url: String,
    pub username: String,
    pub password: String,
    pub notes: String,
    #[serde(default)]
    pub deleted: bool,
}
#[derive(Serialize)]
pub struct AccountSummary {
    pub id: String,
    pub name: String,
    pub url: String,
    pub username: String,
    pub notes: String,
    pub deleted: bool,
}
pub struct Vault {
    path: PathBuf,
}
impl Vault {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
    fn read(&self) -> Result<Vec<Account>> {
        if !self.path.exists() {
            return Ok(vec![]);
        }
        let bytes = fs::read(&self.path).map_err(|e| format!("读取保险箱失败：{e}"))?;
        let mut plain = crypt(&bytes, false)?;
        let result =
            serde_json::from_slice(&plain).map_err(|_| "保险箱内容校验失败，请选择有效备份".into());
        plain.fill(0);
        result
    }
    fn write(&self, items: &[Account]) -> Result<()> {
        let mut plain = serde_json::to_vec(items).map_err(|e| e.to_string())?;
        let encrypted = crypt(&plain, true);
        plain.fill(0);
        let encrypted = encrypted?;
        atomic_write(&self.path, &encrypted)
    }
    pub fn list(&self) -> Result<Vec<AccountSummary>> {
        Ok(self
            .read()?
            .into_iter()
            .map(|a| AccountSummary {
                id: a.id,
                name: a.name,
                url: a.url,
                username: a.username,
                notes: a.notes,
                deleted: a.deleted,
            })
            .collect())
    }
    pub fn get(&self, id: &str) -> Result<Account> {
        self.read()?
            .into_iter()
            .find(|a| a.id == id && !a.deleted)
            .ok_or("账号已移入回收站，请先还原".into())
    }
    pub fn save(&self, mut account: Account) -> Result<String> {
        account.name = account.name.trim().into();
        if account.name.is_empty()
            || account.name.chars().count() > 200
            || account.username.len() > 4096
            || account.password.len() > 16384
            || account.notes.len() > 100000
            || account.url.len() > 4096
        {
            return Err("请填写名称，并缩短过长的字段".into());
        }
        let mut accounts = self.read()?;
        if account.id.is_empty() {
            account.id = uuid::Uuid::new_v4().to_string()
        } else if !accounts.iter().any(|a| a.id == account.id && !a.deleted) {
            return Err("账号已变更，请刷新后重新编辑".into());
        }
        account.deleted = false;
        let id = account.id.clone();
        accounts.retain(|a| a.id != id);
        accounts.push(account);
        self.write(&accounts)?;
        Ok(id)
    }
    pub fn trash(&self, id: &str, deleted: bool) -> Result<()> {
        let mut items = self.read()?;
        let item = items
            .iter_mut()
            .find(|a| a.id == id)
            .ok_or("账号已不存在")?;
        item.deleted = deleted;
        self.write(&items)
    }
    pub fn backup(&self) -> Result<String> {
        let bytes = if self.path.exists() {
            fs::read(&self.path).map_err(|e| e.to_string())?
        } else {
            crypt(b"[]", true)?
        };
        let dir = self.path.parent().unwrap().join("vault-backups");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let name = format!("vault-{}.bin", uuid::Uuid::new_v4());
        atomic_write(&dir.join(&name), &bytes)?;
        Ok(name)
    }
    pub fn backups(&self) -> Result<Vec<String>> {
        let dir = self.path.parent().unwrap().join("vault-backups");
        if !dir.exists() {
            return Ok(vec![]);
        }
        let mut names = vec![];
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("vault-")
                && name.ends_with(".bin")
                && entry.file_type().map_err(|e| e.to_string())?.is_file()
            {
                names.push(name)
            }
        }
        names.sort();
        Ok(names)
    }
    pub fn restore(&self, name: &str) -> Result<String> {
        if !name.starts_with("vault-") || !name.ends_with(".bin") || name.contains(['/', '\\', ':'])
        {
            return Err("请选择有效的保险箱备份".into());
        }
        let bytes = fs::read(self.path.parent().unwrap().join("vault-backups").join(name))
            .map_err(|e| e.to_string())?;
        let mut plain = crypt(&bytes, false)?;
        let valid =
            serde_json::from_slice::<Vec<Account>>(&plain).map_err(|_| "保险箱备份校验失败");
        plain.fill(0);
        valid?;
        let safety = self.backup()?;
        atomic_write(&self.path, &bytes)?;
        Ok(safety)
    }
}
fn atomic_write(path: &Path, data: &[u8]) -> Result<()> {
    fs::create_dir_all(path.parent().ok_or("路径无效")?).map_err(|e| e.to_string())?;
    let temp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|e| e.to_string())?;
    file.write_all(data)
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    drop(file);
    replace(&temp, path).map_err(|e| {
        let _ = fs::remove_file(temp);
        e
    })
}
#[cfg(windows)]
fn replace(from: &Path, to: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileExW(a: *const u16, b: *const u16, flags: u32) -> i32;
    }
    let a: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
    let b: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
    if unsafe { MoveFileExW(a.as_ptr(), b.as_ptr(), 9) } == 0 {
        return Err("保险箱写入失败，原文件已保留".into());
    }
    Ok(())
}
#[cfg(not(windows))]
fn replace(from: &Path, to: &Path) -> Result<()> {
    fs::rename(from, to).map_err(|e| e.to_string())
}
#[cfg(windows)]
fn crypt(bytes: &[u8], protect: bool) -> Result<Vec<u8>> {
    use std::ffi::c_void;
    #[repr(C)]
    struct Blob {
        size: u32,
        data: *mut u8,
    }
    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            input: *const Blob,
            description: *const u16,
            entropy: *const Blob,
            reserved: *mut c_void,
            prompt: *mut c_void,
            flags: u32,
            output: *mut Blob,
        ) -> i32;
        fn CryptUnprotectData(
            input: *const Blob,
            description: *mut *mut u16,
            entropy: *const Blob,
            reserved: *mut c_void,
            prompt: *mut c_void,
            flags: u32,
            output: *mut Blob,
        ) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(mem: *mut c_void) -> *mut c_void;
    }
    if bytes.len() > u32::MAX as usize {
        return Err("保险箱文件过大".into());
    }
    let input = Blob {
        size: bytes.len() as u32,
        data: bytes.as_ptr() as *mut u8,
    };
    let mut output = Blob {
        size: 0,
        data: std::ptr::null_mut(),
    };
    let success = unsafe {
        if protect {
            CryptProtectData(
                &input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                1,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                1,
                &mut output,
            )
        }
    };
    if success == 0 {
        return Err("Windows用户加密服务无法读取此保险箱，请使用创建它的Windows账户".into());
    }
    let result = unsafe { std::slice::from_raw_parts(output.data, output.size as usize).to_vec() };
    unsafe {
        if !protect {
            std::ptr::write_bytes(output.data, 0, output.size as usize)
        }
        LocalFree(output.data.cast());
    }
    Ok(result)
}
#[cfg(not(windows))]
fn crypt(_bytes: &[u8], _protect: bool) -> Result<Vec<u8>> {
    Err("当前保险箱加密适配为Windows用户级加密".into())
}
#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn encrypted_crud_backup_and_trash() {
        let dir = std::env::temp_dir().join(format!("partner-vault-{}", uuid::Uuid::new_v4()));
        let v = Vault::new(dir.join("vault.bin"));
        let id = v
            .save(Account {
                id: "".into(),
                name: "测试账号".into(),
                url: "".into(),
                username: "sample-user".into(),
                password: "SECRET-test-密码".into(),
                notes: "备注".into(),
                deleted: false,
            })
            .unwrap();
        assert!(!fs::read(&v.path)
            .unwrap()
            .windows(b"SECRET".len())
            .any(|w| w == b"SECRET"));
        assert_eq!(v.get(&id).unwrap().password, "SECRET-test-密码");
        let backup = v.backup().unwrap();
        v.trash(&id, true).unwrap();
        assert!(v.get(&id).is_err());
        v.trash(&id, false).unwrap();
        assert!(v.get(&id).is_ok());
        v.restore(&backup).unwrap();
        assert!(v.get(&id).is_ok());
        assert!(v.restore("../bad.bin").is_err());
        drop(v);
        fs::remove_dir_all(dir).unwrap();
    }
}
