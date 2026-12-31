//! FreeMD Tauri commands — port of the former Electron IPC bridge.
//!
//! Every command exposed here mirrors a method on the renderer's `window.freemd`
//! bridge so the frontend can stay largely untouched.

use crate::log::LogState;
use base64::Engine;
use serde::Serialize;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, FilePath, MessageDialogButtons};

/// Transient state shared between commands and the app setup.
pub struct SettingsState {
    pub pending_open_path: Mutex<Option<String>>,
    /// 前端确认丢弃未保存修改后置为 true，第二次 CloseRequested 放行，真正退出。
    pub force_close: Mutex<bool>,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            pending_open_path: Mutex::new(None),
            force_close: Mutex::new(false),
        }
    }
}

const MD_EXTENSIONS: [&str; 6] = [".md", ".markdown", ".mdown", ".mkd", ".mdx", ".txt"];

#[derive(Serialize)]
pub struct Doc {
    pub path: String,
    pub dir: String,
    pub name: String,
    pub content: String,
    pub mtime_ms: f64,
}

#[derive(Serialize, Default)]
pub struct TreeNode {
    #[serde(rename = "type")]
    pub ty: String,
    pub name: String,
    pub path: String,
    pub children: Vec<TreeNode>,
}

/* ------------------------------------------------------------------ helpers */

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn settings_path(app: &AppHandle) -> PathBuf {
    let dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    let _ = fs::create_dir_all(&dir);
    dir.join("settings.json")
}

fn default_settings() -> Value {
    json!({
        "theme": "dark",
        "view": "preview",
        "recent": [],
        "lastFile": null,
        "previewFontSize": 16,
        "splitRatio": 0.52,
        "drawerOpen": false,
        "drawerWidth": 232,
        "pinned": "pinned",
        "bounds": null
    })
}

fn load_settings(app: &AppHandle) -> Value {
    let path = settings_path(app);
    match fs::read_to_string(&path) {
        Ok(raw) => match serde_json::from_str::<Value>(&raw) {
            Ok(Value::Object(map)) => {
                let mut base = default_settings();
                if let Some(base_map) = base.as_object_mut() {
                    for (k, v) in map.iter() {
                        base_map.insert(k.clone(), v.clone());
                    }
                }
                base
            }
            _ => default_settings(),
        },
        Err(_) => default_settings(),
    }
}

fn save_settings(app: &AppHandle, settings: &Value) {
    let path = settings_path(app);
    if let Ok(text) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(&path, text);
    }
}

fn fp_to_string(fp: FilePath) -> Option<String> {
    fp.into_path()
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
}

fn read_document(path: &str) -> Result<Doc, String> {
    let p = PathBuf::from(path);
    let meta = fs::metadata(&p).map_err(|e| e.to_string())?;
    if meta.is_dir() {
        return Err("这是一个文件夹".to_string());
    }
    let content = fs::read_to_string(&p).map_err(|e| e.to_string())?;
    let mtime_ms = meta
        .modified()
        .ok()
        .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64() * 1000.0)
        .unwrap_or(0.0);
    Ok(Doc {
        path: p.to_string_lossy().into_owned(),
        dir: p
            .parent()
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_default(),
        name: p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        content,
        mtime_ms,
    })
}

fn build_tree(root: &Path, depth: usize, budget: &mut i32) -> Vec<TreeNode> {
    if depth > 6 || *budget > 3000 {
        return Vec::new();
    }
    let entries = match fs::read_dir(root) {
        Ok(e) => e,
        Err(_) => return Vec::new(),
    };

    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir {
            if !name.starts_with('.') && name != "node_modules" {
                dirs.push(path);
            }
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if MD_EXTENSIONS.contains(&format!(".{}", ext.to_lowercase()).as_str()) {
                files.push(path);
            }
        }
    }
    dirs.sort_by(|a, b| {
        a.file_name()
            .cmp(&b.file_name())
    });
    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

    let mut nodes: Vec<TreeNode> = Vec::new();
    for d in dirs {
        let children = build_tree(&d, depth + 1, budget);
        if !children.is_empty() {
            nodes.push(TreeNode {
                ty: "dir".into(),
                name: d.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                path: d.to_string_lossy().into_owned(),
                children,
            });
        }
    }
    for f in files {
        *budget += 1;
        if *budget > 3000 {
            break;
        }
        nodes.push(TreeNode {
            ty: "file".into(),
            name: f.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path: f.to_string_lossy().into_owned(),
            children: Vec::new(),
        });
    }
    nodes
}

fn add_recent(settings: &mut Value, file_path: &str) -> Value {
    let name = Path::new(file_path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut list = settings
        .get("recent")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    list.retain(|it| it.get("path").and_then(|p| p.as_str()) != Some(file_path));
    list.insert(
        0,
        json!({ "path": file_path, "name": name, "at": now_ms() }),
    );
    list.truncate(12);
    settings["recent"] = Value::Array(list.clone());
    Value::Array(list)
}

/* ------------------------------------------------------------------ commands */

#[tauri::command]
pub fn app_info() -> Value {
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "name": "FreeMD",
        "platform": std::env::consts::OS,
        "rendererDir": "",
        "vendorDir": ""
    })
}

#[tauri::command]
pub fn welcome() -> String {
    include_str!("../../src/renderer/welcome.md").to_string()
}

#[tauri::command]
pub fn take_open_path(state: State<SettingsState>) -> Option<String> {
    state.pending_open_path.lock().ok()?.take()
}

#[tauri::command]
pub fn write_log(state: State<LogState>, level: String, message: String, stack: Option<String>) {
    state.log(&level, &message, stack.as_deref());
}

/// 后端内部埋点：写入与前端日志同一份文件，便于定位关闭/启动等链路问题。
pub fn log_backend(app: &AppHandle, msg: &str) {
    if let Some(log_state) = app.try_state::<LogState>() {
        log_state.log("INFO", msg, None);
    }
}

#[tauri::command]
pub fn settings_get(app: AppHandle) -> Value {
    load_settings(&app)
}

#[tauri::command]
pub fn settings_set(app: AppHandle, patch: Value) -> Value {
    let mut settings = load_settings(&app);
    if let (Some(patch), Some(map)) = (patch.as_object(), settings.as_object_mut()) {
        for (k, v) in patch {
            map.insert(k.clone(), v.clone());
        }
    }
    save_settings(&app, &settings);
    settings
}

#[tauri::command]
pub fn recent_add(app: AppHandle, file_path: String) -> Value {
    let mut settings = load_settings(&app);
    let list = add_recent(&mut settings, &file_path);
    save_settings(&app, &settings);
    list
}

#[tauri::command]
pub fn recent_clear(app: AppHandle) -> Value {
    let mut settings = load_settings(&app);
    settings["recent"] = json!([]);
    save_settings(&app, &settings);
    json!([])
}

#[tauri::command]
pub async fn file_open_dialog(app: AppHandle) -> Option<Doc> {
    let fp = app
        .dialog()
        .file()
        .add_filter("Markdown", &["md", "markdown", "mdown", "mkd", "mdx"])
        .add_filter("纯文本", &["txt"])
        .blocking_pick_file()?;
    let path = fp_to_string(fp)?;
    read_document(&path).ok()
}

#[tauri::command]
pub fn read_file(file_path: String) -> Value {
    match read_document(&file_path) {
        Ok(doc) => json!({ "ok": true, "path": doc.path, "dir": doc.dir, "name": doc.name, "content": doc.content, "mtimeMs": doc.mtime_ms }),
        Err(error) => json!({ "ok": false, "error": error }),
    }
}

#[tauri::command]
pub fn write_file(file_path: String, content: String) -> Value {
    let p = PathBuf::from(&file_path);
    if let Err(e) = fs::write(&p, content) {
        return json!({ "ok": false, "error": e.to_string() });
    }
    let mtime_ms = fs::metadata(&p)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64() * 1000.0)
        .unwrap_or(0.0);
    json!({ "ok": true, "path": p.to_string_lossy().into_owned(), "mtimeMs": mtime_ms })
}

#[tauri::command]
pub async fn save_dialog(app: AppHandle, suggested_name: Option<String>) -> Option<String> {
    let mut builder = app
        .dialog()
        .file()
        .add_filter("Markdown", &["md"])
        .add_filter("纯文本", &["txt"]);
    if let Some(name) = suggested_name {
        builder = builder.set_file_name(name);
    }
    let fp = builder.blocking_save_file()?;
    fp_to_string(fp)
}

#[tauri::command]
pub async fn folder_open_dialog(app: AppHandle) -> Option<Value> {
    let fp = app.dialog().file().blocking_pick_folder()?;
    let root = fp_to_string(fp)?;
    let mut budget = 0;
    let children = build_tree(Path::new(&root), 0, &mut budget);
    let name = Path::new(&root)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| root.clone());
    Some(json!({ "root": root, "name": name, "children": children }))
}

#[tauri::command]
pub fn read_tree(root: String) -> Value {
    let mut budget = 0;
    let children = build_tree(Path::new(&root), 0, &mut budget);
    json!({ "ok": true, "root": root, "name": Path::new(&root).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or(root.clone()), "children": children })
}

#[tauri::command]
pub fn save_pasted_image(app: AppHandle, data_url: String, doc_path: Option<String>) -> Value {
    let parts: Vec<&str> = data_url.splitn(2, ',').collect();
    if parts.len() != 2 {
        return json!({ "ok": false, "error": "不支持的图片格式" });
    }
    let mime = parts[0].trim_start_matches("data:");
    let ext = match mime.split('/').nth(1).unwrap_or("png") {
        "jpeg" => "jpg",
        other => other,
    };
    let decoded = match base64::engine::general_purpose::STANDARD.decode(parts[1]) {
        Ok(b) => b,
        Err(_) => return json!({ "ok": false, "error": "图片编码无法解析" }),
    };
    let base_dir = match doc_path {
        Some(p) => PathBuf::from(&p)
            .parent()
            .map(|d| d.to_path_buf())
            .unwrap_or_else(|| app.path().picture_dir().unwrap_or_else(|_| PathBuf::from("."))),
        None => app.path().picture_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };
    let asset_dir = base_dir.join("assets");
    if let Err(e) = fs::create_dir_all(&asset_dir) {
        return json!({ "ok": false, "error": e.to_string() });
    }
    let name = format!("image-{}.{}", now_ms(), ext);
    let target = asset_dir.join(&name);
    if let Err(e) = fs::write(&target, decoded) {
        return json!({ "ok": false, "error": e.to_string() });
    }
    json!({
        "ok": true,
        "relative": format!("assets/{}", name),
        "absolute": target.to_string_lossy().into_owned()
    })
}

#[tauri::command]
pub fn save_svg(app: AppHandle, suggested_name: String, content: String) -> Value {
    let name = suggested_name
        .replace(|c: char| r#"\/:*?"<>|"#.contains(c), "-");
    let target = match app
        .dialog()
        .file()
        .add_filter("SVG 矢量图", &["svg"])
        .set_file_name(format!("{}.svg", name))
        .blocking_save_file()
    {
        Some(fp) => match fp_to_string(fp) {
            Some(p) => p,
            None => return json!({ "ok": false, "canceled": true }),
        },
        None => return json!({ "ok": false, "canceled": true }),
    };
    let target = if !target.to_lowercase().ends_with(".svg") {
        format!("{}.svg", target)
    } else {
        target
    };
    if let Err(e) = fs::write(&target, content) {
        return json!({ "ok": false, "error": e.to_string() });
    }
    json!({ "ok": true, "path": target })
}

#[tauri::command]
pub fn confirm_unsaved(app: AppHandle, name: String) -> String {
    // Tauri 消息框只提供双按钮 + 关闭；关闭窗口按"取消"处理。
    let answer = app
        .dialog()
        .message(format!("「{}」有未保存的修改，是否在继续之前保存这些修改？", name))
        .title("未保存的修改")
        .buttons(MessageDialogButtons::OkCancelCustom(
            "保存".to_string(),
            "不保存".to_string(),
        ))
        .blocking_show();
    if answer {
        "save".to_string()
    } else {
        "discard".to_string()
    }
}

fn sanitize_name(name: &str) -> String {
    name.chars()
        .map(|c| if r#"\/:*?"<>|"#.contains(c) { '-' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

#[cfg(target_os = "windows")]
fn find_edge() -> Option<PathBuf> {
    let system = [
        "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
        "C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe",
    ];
    for candidate in system {
        if Path::new(candidate).exists() {
            return Some(PathBuf::from(candidate));
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let p = PathBuf::from(local).join("Microsoft\\Edge\\Application\\msedge.exe");
        if p.exists() {
            return Some(p);
        }
    }
    None
}

/// 把独立 HTML 文档交给无头浏览器打印成 PDF。
/// Windows 走系统自带 Microsoft Edge（Chromium）的 `--print-to-pdf`；
/// 其它平台本轮暂不接入。
fn print_html_to_pdf(html: &str, pdf_path: &str) -> Result<(), String> {
    if html.is_empty() {
        return Err("文档内容为空".to_string());
    }
    let ts = now_ms();
    let tmp = std::env::temp_dir();
    let html_path = tmp.join(format!("freemd-print-{}.html", ts));
    let profile_dir = tmp.join(format!("freemd-edge-profile-{}", ts));
    fs::write(&html_path, html).map_err(|e| e.to_string())?;

    #[cfg(target_os = "windows")]
    {
        let edge = find_edge().ok_or_else(|| "未找到 Microsoft Edge，无法导出 PDF".to_string())?;
        let html_url = format!(
            "file:///{}",
            html_path.display().to_string().replace('\\', "/")
        );
        let status = Command::new(&edge)
            .arg("--headless=new")
            .arg("--disable-gpu")
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg(&format!("--user-data-dir={}", profile_dir.display()))
            .arg("--no-pdf-header-footer")
            .arg("--print-to-pdf-no-header")
            // 大纲依赖 tagged PDF 结构树；按文档 h1–h6 层级自动生成嵌套书签（Outlines）。
            .arg("--export-tagged-pdf")
            .arg("--generate-pdf-document-outline")
            .arg(&format!("--print-to-pdf={}", PathBuf::from(pdf_path).display()))
            .arg("--virtual-time-budget=3000")
            .arg(&html_url)
            .status()
            .map_err(|e| format!("启动 Edge 失败：{}", e))?;
        if !status.success() {
            let _ = fs::remove_file(&html_path);
            let _ = fs::remove_dir_all(&profile_dir);
            return Err(format!(
                "Edge 导出 PDF 退出码 {}",
                status.code().map(|c| c.to_string()).unwrap_or_else(|| "?".into())
            ));
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (&html_path, &profile_dir, pdf_path);
        let _ = fs::remove_file(&html_path);
        return Err("当前平台暂未接入 PDF 导出".to_string());
    }

    let pdf = PathBuf::from(pdf_path);

    // Edge 无头打印写出 PDF 与进程退出存在时序差（tagged PDF / 大纲生成时更明显），
    // 立即 metadata 可能抢跑到文件尚未落盘而误报 ENOENT。这里轮询等待文件出现且非空。
    let mut pdf_size: Option<u64> = None;
    for attempt in 0..40 {
        match fs::metadata(&pdf) {
            Ok(meta) if meta.len() > 0 => {
                pdf_size = Some(meta.len());
                break;
            }
            // 文件刚创建仍在写入，或尚未落盘：继续等待。
            Ok(_) | Err(_) => {
                if attempt < 39 {
                    std::thread::sleep(std::time::Duration::from_millis(150));
                }
            }
        }
    }

    let cleanup = |html: &Path, profile: &Path| {
        let _ = fs::remove_file(html);
        let _ = fs::remove_dir_all(profile);
    };

    let _size = match pdf_size {
        Some(size) => size,
        None => {
            cleanup(&html_path, &profile_dir);
            return Err("PDF 未生成：等待落盘超时，文件仍未出现或为空".to_string());
        }
    };

    let _ = cleanup(&html_path, &profile_dir);
    Ok(())
}

#[tauri::command]
pub async fn export_pdf(app: AppHandle, payload: Value) -> Value {
    let html = payload
        .get("html")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let title = payload
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("document")
        .to_string();
    let suggested = {
        let n = sanitize_name(&title);
        if n.is_empty() { "document".to_string() } else { n }
    };

    let app_clone = app.clone();
    let worker = tauri::async_runtime::spawn_blocking(move || -> Value {
        // FREEMD_PDF_OUT 旁路保存对话框，便于自动化冒烟测试。
        let pdf_path = match std::env::var("FREEMD_PDF_OUT") {
            Ok(p) if !p.is_empty() => p,
            _ => {
                let fp = app_clone
                    .dialog()
                    .file()
                    .add_filter("PDF", &["pdf"])
                    .set_file_name(format!("{}.pdf", suggested))
                    .blocking_save_file();
                let Some(fp) = fp else {
                    return json!({ "ok": false, "canceled": true });
                };
                match fp_to_string(fp) {
                    Some(p) => p,
                    None => return json!({ "ok": false, "canceled": true }),
                }
            }
        };

        match print_html_to_pdf(&html, &pdf_path) {
            Ok(()) => json!({ "ok": true, "path": pdf_path }),
            Err(e) => json!({ "ok": false, "error": e }),
        }
    });

    match worker.await {
        Ok(value) => value,
        Err(e) => json!({ "ok": false, "error": format!("PDF 任务调度失败：{}", e) }),
    }
}

#[tauri::command]
pub fn set_title(window: WebviewWindow, title: String) {
    let _ = window.set_title(if title.is_empty() { "FreeMD" } else { &title });
}

/* ------------------------------------------------------------- window close */

/// 自定义关闭按钮入口：请求关闭主窗口，仍会经过 CloseRequested 拦截与未保存确认。
#[tauri::command]
pub fn request_close(app: AppHandle) {
    log_backend(&app, "request_close invoked");
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.close();
    }
}

/// 前端确认丢弃未保存修改后调用：置强制关闭标志并真正退出，不再被拦截回调拦下。
#[tauri::command]
pub fn close_confirmed(app: AppHandle, state: State<SettingsState>) {
    log_backend(&app, "close_confirmed invoked, exiting");
    if let Ok(mut guard) = state.force_close.lock() {
        *guard = true;
    }
    app.exit(0);
}

/* --------------------------------------------------------- external launch */

fn spawn_detached(cmd: &str, args: &[&str]) {
    let _ = std::process::Command::new(cmd).args(args).spawn();
}

#[tauri::command]
pub fn open_external(url: String) {
    let scheme_ok = url
        .split(':')
        .next()
        .map(|s| matches!(s, "http" | "https" | "mailto"))
        .unwrap_or(false);
    if !scheme_ok {
        return;
    }
    #[cfg(target_os = "windows")]
    spawn_detached("cmd", &["/c", "start", "", &url]);
    #[cfg(target_os = "macos")]
    spawn_detached("open", &[&url]);
    #[cfg(target_os = "linux")]
    spawn_detached("xdg-open", &[&url]);
}

#[tauri::command]
pub fn show_item_in_folder(path: String) {
    #[cfg(target_os = "windows")]
    spawn_detached("explorer", &["/select,", &path]);
    #[cfg(target_os = "macos")]
    spawn_detached("open", &["-R", &path]);
    #[cfg(target_os = "linux")]
    {
        if let Some(dir) = Path::new(&path).parent() {
            spawn_detached("xdg-open", &[dir.to_string_lossy().as_ref()]);
        }
    }
}

#[tauri::command]
pub fn open_path(path: String) -> String {
    if !path.to_lowercase().ends_with(".pdf") {
        return "仅支持打开 PDF 文件".to_string();
    }
    #[cfg(target_os = "windows")]
    {
        spawn_detached("cmd", &["/c", "start", "", &path]);
        String::new()
    }
    #[cfg(target_os = "macos")]
    {
        spawn_detached("open", &[&path]);
        String::new()
    }
    #[cfg(target_os = "linux")]
    {
        spawn_detached("xdg-open", &[&path]);
        String::new()
    }
}

#[cfg(test)]
mod pdf_pipeline_tests {
    use super::*;

    #[test]
    #[cfg(target_os = "windows")]
    fn print_sample_to_pdf() {
        let stamp = now_ms();
        let out = std::env::temp_dir().join(format!("freemd-pdf-test-{}.pdf", stamp));
        let html = "<!doctype html><html><head><meta charset=\"utf-8\"></head><body><h1>FreeMD 测试标题</h1><p>PDF 导出链路验证：中文与 <strong>加粗</strong>。</p></body></html>";
        let result = print_html_to_pdf(html, out.to_str().unwrap());
        assert!(result.is_ok(), "打印失败：{:?}", result.err());
        let meta = std::fs::metadata(&out).expect("PDF 未生成");
        assert!(meta.len() > 0, "PDF 为空文件");
        let _ = std::fs::remove_file(&out);
    }
}
