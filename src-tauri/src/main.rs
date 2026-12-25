// 防止在发布时在 Windows 上添加额外的控制台窗口，请勿删除！！
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::Manager;
use SmomPublish::appdata_import;
use SmomPublish::cmd_module::auto_start_module;
use SmomPublish::cmd_module::cancel;
use SmomPublish::cmd_module::discovery_module;
use SmomPublish::cmd_module::file_module;
use SmomPublish::cmd_module::parse_sln_module;
use SmomPublish::cmd_module::upload_module;
use SmomPublish::cmd_module::wpf_upgrade_module;

// 了解更多关于 Tauri 命令的信息，请访问：https://tauri.app/v1/guides/features/command
#[tauri::command]
fn greet(name: &str) -> String {
    format!("你好, {}! 欢迎来到 Rust!", name)
}

/// 窗口是否已被前端首次显示（防重复 show / 兜底线程判断用）
static WINDOW_REVEALED: AtomicBool = AtomicBool::new(false);
/// 是否为开机自启（--autostart）启动：该场景静默驻留托盘，前端不得把窗口显示出来
static AUTOSTART_LAUNCH: AtomicBool = AtomicBool::new(false);

/// 显示主窗口：由前端首帧渲染完成后调用
/// 窗口在 tauri.conf.json 中配置为 visible:false，避免 WebView2 加载期的白色底板闪现
#[tauri::command]
fn show_main_window(app_handle: tauri::AppHandle) {
    if AUTOSTART_LAUNCH.load(Ordering::SeqCst) {
        WINDOW_REVEALED.store(true, Ordering::SeqCst);
        return;
    }
    if let Some(window) = app_handle.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
        WINDOW_REVEALED.store(true, Ordering::SeqCst);
    }
}

// 退出应用程序
#[tauri::command]
fn exit_app(code: i32) -> String {
    process::exit(code);
}

/// 获取 MCP 配置
#[tauri::command]
fn get_mcp_config(app_handle: tauri::AppHandle) -> Result<SmomPublish::config::McpConfig, String> {
    let cfg = SmomPublish::config::load(&app_handle);
    Ok(cfg.mcp)
}

/// 更新 MCP 配置（保存后立即生效：启动/停止 MCP 服务）
#[tauri::command]
fn update_mcp_config(
    app_handle: tauri::AppHandle,
    mcp_enabled: Option<bool>,
    mcp_port: Option<u16>,
) -> Result<SmomPublish::config::McpConfig, String> {
    let cfg = SmomPublish::config::update_mcp_config(&app_handle, mcp_enabled, mcp_port)?;
    SmomPublish::mcp::manager::apply(&app_handle);
    Ok(cfg.mcp)
}

/// 获取窗口行为配置（关闭按钮行为）
#[tauri::command]
fn get_window_config(app_handle: tauri::AppHandle) -> SmomPublish::config::WindowConfig {
    SmomPublish::config::load(&app_handle).window
}

/// 更新窗口行为配置（写 config.json，下次点击窗口关闭按钮即按新配置执行）
#[tauri::command]
fn update_window_config(
    app_handle: tauri::AppHandle,
    close_behavior: Option<String>,
) -> Result<SmomPublish::config::WindowConfig, String> {
    let cfg = SmomPublish::config::update_window_config(&app_handle, close_behavior)?;
    Ok(cfg.window)
}

/// 重启应用（安装更新后、导入旧版数据后调用）
///
/// 不用 `@tauri-apps/plugin-process` 的 relaunch：Rust 侧并未引入该插件，
/// 前端调用会因「插件不存在」直接失败（且旧代码把异常吞掉了，表现为点了没反应）。
/// 直接走 Tauri 内置的 `AppHandle::restart` 即可，无需额外依赖与权限。
/// 注意：重启会重新走一遍 `setup`，导入暂存区的数据因此在下次启动时生效。
#[tauri::command]
fn restart_app(app: tauri::AppHandle) {
    app.restart();
}

/// 获取 MCP 运行状态（持久化，不依赖事件时序）
#[tauri::command]
fn get_mcp_status() -> String {
    SmomPublish::config::get_mcp_status()
}

/// 获取 STEP 本机配置（config.json 的 step 段，原 localStorage 记忆迁移至此）
#[tauri::command]
fn get_step_config(
    app_handle: tauri::AppHandle,
) -> Result<std::collections::BTreeMap<String, serde_json::Value>, String> {
    Ok(SmomPublish::config::get_step_config(&app_handle))
}

/// 更新 STEP 本机配置（合并写入；值为 null 删除该键）
#[tauri::command]
fn update_step_config(
    app_handle: tauri::AppHandle,
    entries: std::collections::HashMap<String, serde_json::Value>,
) -> Result<std::collections::BTreeMap<String, serde_json::Value>, String> {
    SmomPublish::config::update_step_config(&app_handle, entries.into_iter().collect())
}

/// 前端回填 MCP 动作执行结果（配合 mcp/bridge.rs 的等待通道）
#[tauri::command]
fn mcp_action_result(
    request_id: String,
    success: bool,
    message: String,
    code: Option<i32>,
) -> bool {
    SmomPublish::mcp::bridge::complete(&request_id, success, message, code)
}

/// 前端执行 MCP 动作期间的心跳（用于判定界面是否僵死；返回 false 表示请求已结束）
#[tauri::command]
fn mcp_action_progress(request_id: String) -> bool {
    SmomPublish::mcp::bridge::progress(&request_id)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_sql::Builder::default().build())
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            if let Some(window) = app.get_webview_window("main") {
                // 如果窗口最小化了，先恢复
                let _ = window.unminimize();
                // 显示window窗口
                let _ = window.show();
                // 然后将窗口激活、置顶
                let _ = window.set_focus();
            }
            println!("应用程序已启动，参数: {:?}, 工作目录: {:?}", args, cwd);
        }))
        .setup(|app| {
            // 旧版应用身份数据导入：在数据库 / config.json 被打开之前，把上次【导入应用数据】
            // 暂存的内容覆盖到当前数据目录（原数据先备份），因此必须放在最前面
            appdata_import::apply_pending(app.handle());

            // 窗口标题动态带版本：标题文本取自 tauri.conf.json，版本取自 Cargo.toml（均派生自 package.json 单一事实源）
            // 注意：webview 内 document.title 不会同步到原生窗口标题，必须在 Rust 侧设置
            if let Some(window) = app.get_webview_window("main") {
                let base = window
                    .title()
                    .unwrap_or_else(|_| "SMOM平台发布工具".to_string());
                let _ = window.set_title(&format!("{} v{}", base, app.package_info().version));
            }

            // 初始化托盘菜单
            SmomPublish::tray::smom_menu(app.handle()).expect("初始化托盘失败，请检查！");

            // 初始化 MCP Server 管理（按配置启动；后续配置变更通过 update_mcp_config 动态启停）
            SmomPublish::mcp::manager::init(app.handle());

            // 开机自启（--autostart）场景：静默驻留系统托盘，不显示主窗口
            let autostart = std::env::args().any(|arg| arg == "--autostart");
            if autostart {
                AUTOSTART_LAUNCH.store(true, Ordering::SeqCst);
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            } else {
                // 兜底：前端加载异常未能调用 show_main_window 时，3 秒后强制显示，避免应用启动后看不见
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    if !WINDOW_REVEALED.load(Ordering::SeqCst) {
                        if let Some(window) = handle.get_webview_window("main") {
                            let _ = window.show();
                        }
                    }
                });
            }

            Ok(())
        })
        // 注册[前端调用]命令
        .invoke_handler(tauri::generate_handler![
            greet,
            exit_app,
            show_main_window,
            auto_start_module::get_auto_start,
            auto_start_module::set_auto_start,
            get_mcp_config,
            update_mcp_config,
            get_window_config,
            update_window_config,
            get_mcp_status,
            mcp_action_result,
            mcp_action_progress,
            restart_app,
            get_step_config,
            update_step_config,
            appdata_import::detect_legacy_app_data,
            appdata_import::import_legacy_app_data,
            appdata_import::list_appdata_backups,
            appdata_import::restore_appdata_backup,
            appdata_import::delete_appdata_backup,
            file_module::exists,
            file_module::create_dir,
            file_module::open_dir,
            file_module::copy_dll_files,
            file_module::copy_dll_files_by_time,
            file_module::copy_path,
            file_module::compress_zip,
            file_module::read_files,
            file_module::delete_paths,
            file_module::move_file,
            file_module::copy_path_by_time,
            file_module::is_dir_empty,
            file_module::build_project_release,
            file_module::build_solution_release,
            file_module::upload_server_files,
            file_module::download_server_files,
            file_module::list_remote_dir,
            file_module::execute_remote_command,
            file_module::execute_local_command,
            file_module::exec_local_command_spawn,
            file_module::execute_local_command_with_working_dir,
            file_module::server_connection,
            file_module::un_zip,
            file_module::read_all_dlls,
            file_module::read_dlls_in_date_range,
            file_module::save_content_to_file,
            file_module::read_content_to_file,
            file_module::zip_dir,
            file_module::zip_dirs,
            file_module::get_encryption_key,
            file_module::find_tf_exe_path,
            file_module::find_msbuild_path,
            file_module::find_git_exe_path,
            file_module::delete_files_with_prefix,
            file_module::copy_sie_dlls,
            file_module::copy_non_sie_dlls,
            file_module::copy_dll_files_by_name,
            file_module::read_dlls_by_name,
            file_module::collect_wpf_assemblies,
            file_module::read_latest_mtime,
            file_module::invalidate_ssh_session,
            cancel::set_publish_cancel,
            cancel::set_file_op_cancel,
            cancel::cancel_remote_command,
            cancel::cancel_service_discovery,
            upload_module::sync_dir_to_server,
            upload_module::cancel_sync_upload,
            discovery_module::discover_local_services,
            discovery_module::discover_remote_windows_services,
            discovery_module::discover_remote_docker_containers,
            wpf_upgrade_module::upgrade_module_version,
            parse_sln_module::parse_sln_project,
            parse_sln_module::find_assembly_name,
        ])
        // 保持前端在后台运行（关闭按钮行为按设置页配置：minimize 隐藏到托盘 / exit 退出程序）
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // 每次点击关闭时读最新落盘配置，避免依赖前端内存状态（前端未加载完也能取到正确值）
                let close_behavior = SmomPublish::config::load(window.app_handle())
                    .window
                    .close_behavior;
                if close_behavior == SmomPublish::config::CLOSE_BEHAVIOR_EXIT {
                    // 走正常退出流程（触发 RunEvent::Exit），让 MCP 服务等资源被清理
                    api.prevent_close();
                    window.app_handle().exit(0);
                    return;
                }
                if let Err(e) = window.hide() {
                    eprintln!("隐藏窗口失败: {:?}", e);
                }
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("运行Tauri应用程序出错，请检查！");

    // 应用退出时停止 MCP 服务（清理管理循环）
    SmomPublish::mcp::manager::stop_after_run();
}
