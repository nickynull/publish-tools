/// Docker 挂载点映射，对应 `docker inspect` 的 `Mounts` 元素
///
/// 前端 TS 类型为 `DiscoveryMount { Source, Destination }`，此处通过
/// `serde(rename)` 使序列化产出大写键，同时保持 Rust 字段的 snake_case
/// 访问（`mount.source`）以兼容既有单测。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Mount {
    #[serde(rename = "Source")]
    pub source: String,
    #[serde(rename = "Destination")]
    pub destination: String,
}

/// 发现结果项，对应 TS `DiscoveryItem`
///
/// 序列化采用 `camelCase` 以与 `src/types/discovery.d.ts` 保持一致：
/// `serviceName / displayName / rawPath / suggestedPublishPath` 等。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryItem {
    pub service_name: String,
    pub display_name: String,
    pub raw_path: String,
    pub suggested_publish_path: String,
    pub source: String,
    pub container_id: Option<String>,
    pub mounts: Option<Vec<Mount>>,
    pub image: Option<String>,
}

/// 服务发现扫描结果：条目 + 是否被手动停止（停止时保留已识别条目）
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryScanResult {
    pub items: Vec<DiscoveryItem>,
    pub cancelled: bool,
}

/// 服务发现进度事件名（前端据此显示当前扫描前缀/容器）
const DISCOVERY_PROGRESS_EVENT: &str = "service-discovery-progress";

/// 向前端推送服务发现进度
fn emit_discovery_progress(
    app: &tauri::AppHandle,
    stage: &str,
    index: usize,
    total: usize,
    label: &str,
    found: usize,
) {
    use tauri::Emitter;
    let _ = app.emit(
        DISCOVERY_PROGRESS_EVENT,
        serde_json::json!({
            "stage": stage,
            "index": index,
            "total": total,
            "label": label,
            "found": found,
        }),
    );
}

/// 大小写不敏感的前缀匹配
///
/// 若 `prefixes` 中任一项是 `name` 的前缀（忽略大小写），返回 true。
pub fn matches_prefix(name: &str, prefixes: &[String]) -> bool {
    let lower = name.to_lowercase();
    prefixes
        .iter()
        .any(|p| lower.starts_with(&p.to_lowercase()))
}

/// 清洗 Windows 服务 PathName，提取真实可发布目录
///
/// 逻辑复刻 Qt 遗留实现（spec §6.3）：
/// 1) 去引号
/// 2) 截断 `-instance` 及其后参数
/// 3) 若含 `dotnet.exe`（大小写不敏感），取其后的可执行路径
/// 4) 取 parent 目录
///
/// 返回的分隔符保持系统原生（Windows 下为 `\`），以满足现有单测的 verbatim 断言；
/// 若需前端统一展示为 `/`，由调用方自行 `replace('\\', "/")`。
pub fn extract_real_path(path_name: &str) -> String {
    if path_name.trim().is_empty() {
        return "".into();
    }
    // 1) 去引号
    let mut s = path_name.replace('"', "");
    // 2) 找 -instance 前截断
    if let Some(idx) = s.find("-instance") {
        s = s[..idx].trim().to_string();
    }
    // 3) 若含 dotnet.exe，取其后
    let keyword = "dotnet.exe";
    let exe_path = if let Some(pos) = s.to_lowercase().find(keyword) {
        s[pos + keyword.len()..].trim().to_string()
    } else {
        s.trim().to_string()
    };
    if exe_path.is_empty() {
        return "".into();
    }
    // 4) 取 parent 目录 — 分隔符无关（同时处理 / 与 \），避免 Linux 宿主上 Path::parent 对 Windows 路径失效
    if let Some(idx) = exe_path.rfind(['/', '\\']) {
        return exe_path[..idx].to_string();
    }
    "".into()
}

/// 解析 `docker inspect` 的 `.Mounts` JSON 数组字符串
///
/// `inspect_json` 为 JSON 数组字符串，例如：
/// `[{"Source":"/data/sie/webapi","Destination":"/app","Type":"bind"}]`
/// 非法 JSON 或非数组时返回空 Vec；跳过 Source 为空的条目。
pub fn parse_docker_inspect_mounts(inspect_json: &str) -> Vec<Mount> {
    let v: serde_json::Value =
        serde_json::from_str(inspect_json).unwrap_or(serde_json::Value::Null);
    let arr = match v.as_array() {
        Some(a) => a,
        None => return vec![],
    };
    arr.iter()
        .filter_map(|o| {
            let src = o.get("Source")?.as_str()?.to_string();
            let dst = o.get("Destination")?.as_str().unwrap_or("").to_string();
            if src.is_empty() {
                None
            } else {
                Some(Mount {
                    source: src,
                    destination: dst,
                })
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// 本机 Windows 服务发现（Win32 API，spawn_blocking）
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn discover_local_services_blocking(prefixes: &[String]) -> Result<Vec<DiscoveryItem>, String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Services::{
        CloseServiceHandle, EnumServicesStatusExW, OpenSCManagerW, OpenServiceW,
        QueryServiceConfigW, ENUM_SERVICE_STATUS_PROCESSW, QUERY_SERVICE_CONFIGW,
        SC_ENUM_PROCESS_INFO, SC_HANDLE, SC_MANAGER_ENUMERATE_SERVICE, SERVICE_QUERY_CONFIG,
        SERVICE_STATE_ALL, SERVICE_WIN32,
    };

    unsafe {
        let scm: SC_HANDLE =
            OpenSCManagerW(None, None, SC_MANAGER_ENUMERATE_SERVICE).map_err(|e| {
                let msg = e.message();
                if msg.contains("5") || format!("{e:?}").contains("Access") {
                    return "本机扫描需要管理员权限，请以管理员身份重开应用后重试".to_string();
                }
                format!("打开服务管理器失败: {e:?} - {msg}")
            })?;

        // 确保句柄在所有路径下关闭
        struct ScmGuard(SC_HANDLE);
        impl Drop for ScmGuard {
            fn drop(&mut self) {
                unsafe {
                    let _ = CloseServiceHandle(self.0);
                }
            }
        }
        let _scm_guard = ScmGuard(scm);

        // 第一次调用获取所需字节数（预期返回 ERROR_MORE_DATA）
        let mut bytes_needed: u32 = 0;
        let mut services_returned: u32 = 0;
        let mut resume_handle: u32 = 0;
        let _ = EnumServicesStatusExW(
            scm,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            None,
            &mut bytes_needed,
            &mut services_returned,
            Some(&mut resume_handle as *mut u32),
            None,
        );
        if bytes_needed == 0 {
            return Ok(vec![]);
        }

        let mut buffer = vec![0u8; bytes_needed as usize];
        // 重置 resume_handle 后重新枚举
        resume_handle = 0;
        EnumServicesStatusExW(
            scm,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            Some(buffer.as_mut_slice()),
            &mut bytes_needed,
            &mut services_returned,
            Some(&mut resume_handle as *mut u32),
            None,
        )
        .map_err(|e| format!("枚举服务失败: {e:?} - {}", e.message()))?;
        if services_returned == 0 {
            return Ok(vec![]);
        }

        let services = std::slice::from_raw_parts(
            buffer.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW,
            services_returned as usize,
        );

        let mut items = Vec::new();
        for svc in services {
            let name = svc.lpServiceName.to_string().unwrap_or_default();
            let display = svc.lpDisplayName.to_string().unwrap_or_default();
            if !matches_prefix(&name, prefixes) {
                continue;
            }

            // 查询 PathName
            let mut path_name = String::new();
            // 将 service name 转为 PCWSTR
            let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            if let Ok(handle) = OpenServiceW(scm, PCWSTR(wide.as_ptr()), SERVICE_QUERY_CONFIG) {
                // 先获取所需字节
                let mut needed: u32 = 0;
                let _ = QueryServiceConfigW(handle, None, 0, &mut needed);
                if needed > 0 {
                    let mut cfg_buf = vec![0u8; needed as usize];
                    let cfg_ptr = cfg_buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW;
                    if QueryServiceConfigW(handle, Some(cfg_ptr), needed, &mut needed).is_ok() {
                        let cfg = &*cfg_ptr;
                        if !cfg.lpBinaryPathName.is_null() {
                            path_name = cfg.lpBinaryPathName.to_string().unwrap_or_default();
                        }
                    }
                }
                let _ = CloseServiceHandle(handle);
            }

            let raw_path = path_name.clone();
            let suggested = extract_real_path(&path_name);

            items.push(DiscoveryItem {
                service_name: name.clone(),
                display_name: if display.is_empty() {
                    name.clone()
                } else {
                    display
                },
                raw_path,
                suggested_publish_path: suggested,
                source: "win32".to_string(),
                container_id: None,
                mounts: None,
                image: None,
            });
        }

        Ok(items)
    }
}

/// 本机 Windows 服务发现（Tauri 命令）
///
/// Windows 下走 Win32 API（`spawn_blocking` 避免阻塞 Tokio），非 Windows 返回 Err。
#[tauri::command]
pub async fn discover_local_services(prefixes: Vec<String>) -> Result<Vec<DiscoveryItem>, String> {
    #[cfg(not(windows))]
    {
        let _ = prefixes;
        return Err("仅 Windows 支持本机扫描".into());
    }
    #[cfg(windows)]
    {
        let items =
            tokio::task::spawn_blocking(move || discover_local_services_blocking(&prefixes))
                .await
                .map_err(|e| e.to_string())??;
        Ok(items)
    }
}

// ---------------------------------------------------------------------------
// 远端 Windows 服务发现（SSH + PowerShell）
// ---------------------------------------------------------------------------

#[derive(Debug, serde::Deserialize)]
struct RemoteWinServiceRaw {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "PathName")]
    path_name: Option<String>,
}

/// 解析 PowerShell `ConvertTo-Json -Compress` 输出（单对象/数组/空）
fn parse_remote_win_services(out: &str) -> Result<Vec<RemoteWinServiceRaw>, String> {
    let trimmed = out.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return Ok(vec![]);
    }
    let value: serde_json::Value =
        serde_json::from_str(trimmed).map_err(|e| format!("解析远端服务 JSON 失败: {e}"))?;
    if value.is_array() {
        serde_json::from_value(value).map_err(|e| format!("解析远端服务 JSON 失败: {e}"))
    } else if value.is_object() {
        let one: RemoteWinServiceRaw =
            serde_json::from_value(value).map_err(|e| format!("解析远端服务 JSON 失败: {e}"))?;
        Ok(vec![one])
    } else {
        Err("远端返回的服务 JSON 格式异常".to_string())
    }
}

/// 远端服务条目转前端发现项
fn remote_win_service_to_item(svc: RemoteWinServiceRaw) -> DiscoveryItem {
    let raw = svc.path_name.unwrap_or_default();
    let suggested = extract_real_path(&raw);
    DiscoveryItem {
        service_name: svc.name.clone(),
        display_name: svc.name,
        raw_path: raw,
        suggested_publish_path: suggested,
        source: "win32".to_string(),
        container_id: None,
        mounts: None,
        image: None,
    }
}

/// 远端 Windows 服务发现（Tauri 命令）
///
/// 单次执行 PowerShell 全量查询 `Get-CimInstance Win32_Service`，解析后按配置前缀
/// 精确过滤并去重。走 `remote_command_cancellable` 独立非阻塞会话：全程可点【停止】
/// 立即返回 `cancelled=true`，且不受连接池 30s 读超时限制。
#[tauri::command]
pub async fn discover_remote_windows_services(
    app: tauri::AppHandle,
    username: String,
    password: String,
    server: String,
    prefixes: Vec<String>,
) -> Result<DiscoveryScanResult, String> {
    if crate::cmd_module::cancel::is_service_discovery_cancelled() {
        return Ok(DiscoveryScanResult {
            items: vec![],
            cancelled: true,
        });
    }
    emit_discovery_progress(&app, "windows", 1, 1, "全部服务", 0);

    // 末尾必须带换行：PowerShell 5.1 用 `-Command -` 读 stdin 时不会执行没有换行结尾的最后一行
    let script =
        "Get-CimInstance Win32_Service | Select-Object Name,PathName | ConvertTo-Json -Compress\n";
    // 脚本走 stdin 传入（-Command - 从标准输入读脚本）：命令行只含 `-Command -`，
    // 不含引号、管道和长参数，避免远端 sshd/sh 改写引号或截断命令行参数。
    let cmd = "powershell -NoProfile -NonInteractive -Command -";
    let out = match crate::cmd_module::file_module::remote_command_cancellable(
        &username,
        &password,
        &server,
        cmd,
        Some(script),
        crate::cmd_module::cancel::is_service_discovery_cancelled,
    )
    .await
    {
        Ok(out) => out,
        Err(e) if e == crate::cmd_module::cancel::CANCELLED_MSG => {
            return Ok(DiscoveryScanResult {
                items: vec![],
                cancelled: true,
            });
        }
        Err(e) => return Err(format!("远端 Windows 服务查询失败: {e}")),
    };

    let arr = parse_remote_win_services(&out)?;
    let mut seen_names = std::collections::HashSet::new();
    let mut items = Vec::new();
    for svc in arr {
        if !matches_prefix(&svc.name, &prefixes) {
            continue;
        }
        if seen_names.insert(svc.name.to_lowercase()) {
            items.push(remote_win_service_to_item(svc));
        }
    }

    Ok(DiscoveryScanResult {
        items,
        cancelled: false,
    })
}

// ---------------------------------------------------------------------------
// 远端 Docker 容器发现（SSH + docker ps/inspect）
// ---------------------------------------------------------------------------

/// 远端 Docker 容器发现（Tauri 命令）
///
/// 1) `docker ps` 列容器，过滤 Names/Image 命中前缀者
/// 2) 对命中者逐个 `docker inspect --format '{{json .Mounts}}|{{.Config.WorkingDir}}' <id>`
///    解析 Mounts[].Source 作为建议目录；无 Source 时置空，前端展示 WorkingDir 并提示手动填写。
#[tauri::command]
pub async fn discover_remote_docker_containers(
    app: tauri::AppHandle,
    username: String,
    password: String,
    server: String,
    prefixes: Vec<String>,
) -> Result<DiscoveryScanResult, String> {
    if crate::cmd_module::cancel::is_service_discovery_cancelled() {
        return Ok(DiscoveryScanResult {
            items: vec![],
            cancelled: true,
        });
    }
    let ps_cmd = "docker ps --format '{{.ID}}|{{.Names}}|{{.Image}}'";
    let ps_out = match crate::cmd_module::file_module::remote_command_cancellable(
        &username,
        &password,
        &server,
        ps_cmd,
        None,
        crate::cmd_module::cancel::is_service_discovery_cancelled,
    )
    .await
    {
        Ok(out) => out,
        Err(e) if e == crate::cmd_module::cancel::CANCELLED_MSG => {
            return Ok(DiscoveryScanResult {
                items: vec![],
                cancelled: true,
            });
        }
        Err(e) => return Err(format!("docker ps 失败（可能未安装 Docker）：{e}")),
    };

    let mut candidates: Vec<(String, String, String)> = Vec::new();
    for line in ps_out.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() < 3 {
            continue;
        }
        let id = parts[0].trim().to_string();
        let names = parts[1].trim().to_string();
        let image = parts[2].trim().to_string();
        if id.is_empty() {
            continue;
        }
        if matches_prefix(&names, &prefixes) || matches_prefix(&image, &prefixes) {
            candidates.push((id, names, image));
        }
    }

    if candidates.is_empty() {
        return Ok(DiscoveryScanResult {
            items: vec![],
            cancelled: false,
        });
    }

    let mut items = Vec::new();
    let mut cancelled = false;
    let total = candidates.len();
    for (idx, (id, names, image)) in candidates.into_iter().enumerate() {
        if crate::cmd_module::cancel::is_service_discovery_cancelled() {
            cancelled = true;
            break;
        }
        emit_discovery_progress(&app, "docker", idx + 1, total, &names, items.len());
        // 单个容器 inspect，避免批量命令在远端因引号转义出错
        let inspect_cmd = format!(
            "docker inspect --format '{{{{json .Mounts}}}}|{{{{.Config.WorkingDir}}}}' {}",
            id
        );
        let inspect_out = match crate::cmd_module::file_module::remote_command_cancellable(
            &username,
            &password,
            &server,
            &inspect_cmd,
            None,
            crate::cmd_module::cancel::is_service_discovery_cancelled,
        )
        .await
        {
            Ok(out) => out,
            Err(e) if e == crate::cmd_module::cancel::CANCELLED_MSG => {
                cancelled = true;
                break;
            }
            Err(_) => String::new(),
        };

        let trimmed = inspect_out.trim();
        // 形如 '[{"Source":"/data/...","Destination":"/app"}]|/app'
        let (mounts_json, working_dir) = if let Some(idx) = trimmed.rfind('|') {
            (&trimmed[..idx], trimmed[idx + 1..].trim().to_string())
        } else {
            (trimmed, String::new())
        };

        let mounts = parse_docker_inspect_mounts(mounts_json);
        // 按启发式评分挑选最可能是发布目录的挂载（多挂载时不能简单取首个）
        let suggested = pick_publish_mount(&mounts, &working_dir)
            .map(|m| m.source.clone())
            .unwrap_or_default();
        // 无挂载时前端需展示 WorkingDir，此处将原始 mounts_json 与 working_dir 拼到 raw_path 供前端备用
        let raw_path = if mounts_json.trim().is_empty() || mounts_json.trim() == "null" {
            working_dir.clone()
        } else {
            mounts_json.to_string()
        };

        items.push(DiscoveryItem {
            service_name: names.clone(),
            display_name: names.clone(),
            raw_path,
            suggested_publish_path: suggested,
            source: "docker".to_string(),
            container_id: Some(id),
            mounts: Some(mounts),
            image: Some(image),
        });
    }

    Ok(DiscoveryScanResult { items, cancelled })
}

/// 从容器挂载中挑选最可能是「发布目录」的挂载
///
/// 多挂载容器（如同时挂字体、配置、应用目录）不能简单取首个，按以下启发式评分（越高越好）：
/// - Destination 等于容器工作目录（WorkingDir）：+100
/// - 容器工作目录位于 Destination 之下：+60
/// - Destination 命中系统/公共目录黑名单（/usr/share、/etc、/tmp 等）：-80
/// - Source 与 Destination 完全相同（多为系统资源共享，如 /usr/share/fonts）：-20
/// - Source 为 docker named volume 目录（/var/lib/docker/volumes/...）：-60
/// - Destination 路径段越多加微量分（深路径更可能是应用专属目录）
///
/// 同分时取靠前的挂载（保持原始顺序稳定）。
fn pick_publish_mount<'a>(mounts: &'a [Mount], working_dir: &str) -> Option<&'a Mount> {
    mounts.iter().enumerate().max_by_key(|(idx, m)| {
        let mut score = 0i32;
        let dest = m.destination.trim_end_matches('/');
        let wd = working_dir.trim_end_matches('/');
        if !wd.is_empty() {
            if dest == wd {
                score += 100; // 挂载点即容器工作目录
            } else if wd.starts_with(&format!("{dest}/")) {
                score += 60; // 工作目录位于挂载点之下
            }
        }
        const BLACKLIST: [&str; 9] = [
            "/", "/proc", "/sys", "/dev", "/run", "/tmp", "/var/log", "/etc", "/usr/share",
        ];
        if BLACKLIST
            .iter()
            .any(|b| dest == *b || (b.len() > 1 && dest.starts_with(&format!("{b}/"))))
        {
            score -= 80;
        }
        if m.source.trim_end_matches('/') == dest {
            score -= 20;
        }
        if m.source.contains("/docker/volumes/") || m.source.starts_with("/var/lib/docker/") {
            score -= 60;
        }
        score += dest.matches('/').count() as i32;
        (score, std::cmp::Reverse(*idx))
    }).map(|(_, m)| m)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extract_dotnet_with_instance() {
        let s = r#""C:\Program Files\dotnet\dotnet.exe" C:\SIE\WebApiHost\WebApiHost.dll -instance SIE.WebApiHost"#;
        assert_eq!(extract_real_path(s), r"C:\SIE\WebApiHost");
    }
    #[test]
    fn extract_no_dotnet_with_instance() {
        let s = r#"C:\SIE\ScheduleServer\ScheduleServer.exe -instance SIE.ScheduleServer"#;
        assert_eq!(extract_real_path(s), r"C:\SIE\ScheduleServer");
    }
    #[test]
    fn extract_no_instance_keeps_original_parent() {
        let s = r#"C:\SIE\WebApiHost\WebApiHost.exe"#;
        assert!(extract_real_path(s).contains("SIE"));
    }
    #[test]
    fn extract_empty() {
        assert_eq!(extract_real_path(""), "");
    }
    #[test]
    fn parse_mounts() {
        let j = r#"[{"Source":"/data/sie/webapi","Destination":"/app","Type":"bind"}]"#;
        let m = parse_docker_inspect_mounts(j);
        assert_eq!(m[0].source, "/data/sie/webapi");
    }
    #[test]
    fn matches_prefix_case_insensitive() {
        assert!(matches_prefix("SIE.WebApiHost", &["sie.".into()]));
        assert!(!matches_prefix("OtherSvc", &["SIE.".into()]));
    }
    #[test]
    fn remote_win_parse_mock() {
        let json = r#"[{"Name":"SIE.WebApiHost","PathName":"\"C:\\SIE\\WebApiHost\\WebApiHost.exe\" -instance SIE.WebApiHost"}]"#;
        let v: Vec<RemoteWinServiceRaw> = serde_json::from_str(json).unwrap();
        assert_eq!(v.len(), 1);
        assert!(matches_prefix(&v[0].name, &["SIE.".into()]));
        let raw = v[0].path_name.clone().unwrap();
        let suggested = extract_real_path(&raw);
        assert!(suggested.contains("SIE"));
        assert!(suggested.contains("WebApiHost"));
    }
    #[test]
    fn parse_mounts_empty_source_filtered() {
        let j =
            r#"[{"Source":"","Destination":"/app"},{"Source":"/data/ok","Destination":"/app2"}]"#;
        let m = parse_docker_inspect_mounts(j);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].source, "/data/ok");
    }
    #[test]
    fn pick_mount_prefers_working_dir_over_font_mount() {
        // 截图场景：字体挂载在前，应用挂载在后（WorkingDir=/webclient）
        let mounts = vec![
            Mount {
                source: "/usr/share/fonts".into(),
                destination: "/usr/share/fonts".into(),
            },
            Mount {
                source: "/data/smom/server/webclient".into(),
                destination: "/webclient".into(),
            },
        ];
        let picked = pick_publish_mount(&mounts, "/webclient").unwrap();
        assert_eq!(picked.source, "/data/smom/server/webclient");
    }
    #[test]
    fn pick_mount_without_working_dir_avoids_system_mounts() {
        let mounts = vec![
            Mount {
                source: "/usr/share/fonts".into(),
                destination: "/usr/share/fonts".into(),
            },
            Mount {
                source: "/data/smom/server/webapi".into(),
                destination: "/webapi".into(),
            },
        ];
        let picked = pick_publish_mount(&mounts, "").unwrap();
        assert_eq!(picked.source, "/data/smom/server/webapi");
    }
    #[test]
    fn pick_mount_prefers_deeper_app_destination() {
        let mounts = vec![
            Mount {
                source: "/data/share".into(),
                destination: "/data".into(),
            },
            Mount {
                source: "/data/smom/server/schedule".into(),
                destination: "/app/schedule".into(),
            },
        ];
        let picked = pick_publish_mount(&mounts, "").unwrap();
        assert_eq!(picked.source, "/data/smom/server/schedule");
    }
    #[test]
    fn pick_mount_penalizes_named_volume() {
        let mounts = vec![
            Mount {
                source: "/var/lib/docker/volumes/abc/_data".into(),
                destination: "/app".into(),
            },
            Mount {
                source: "/data/smom/server/webapi".into(),
                destination: "/webapi".into(),
            },
        ];
        let picked = pick_publish_mount(&mounts, "").unwrap();
        assert_eq!(picked.source, "/data/smom/server/webapi");
    }
    #[test]
    fn pick_mount_tie_keeps_first() {
        let mounts = vec![
            Mount {
                source: "/data/a".into(),
                destination: "/a".into(),
            },
            Mount {
                source: "/data/b".into(),
                destination: "/b".into(),
            },
        ];
        let picked = pick_publish_mount(&mounts, "").unwrap();
        assert_eq!(picked.source, "/data/a");
    }
    #[test]
    fn discovery_item_serde_camel_case() {
        let item = DiscoveryItem {
            service_name: "SIE.WebApiHost".into(),
            display_name: "SIE.WebApiHost".into(),
            raw_path: r"C:\SIE\WebApiHost\WebApiHost.exe".into(),
            suggested_publish_path: r"C:\SIE\WebApiHost".into(),
            source: "win32".into(),
            container_id: None,
            mounts: None,
            image: None,
        };
        let j = serde_json::to_string(&item).unwrap();
        assert!(j.contains("serviceName"));
        assert!(j.contains("suggestedPublishPath"));
        assert!(!j.contains("service_name"));
    }
    #[test]
    fn mount_serde_capital_keys() {
        let m = Mount {
            source: "/data/sie/webapi".into(),
            destination: "/app".into(),
        };
        let j = serde_json::to_string(&m).unwrap();
        assert!(j.contains("\"Source\""));
        assert!(j.contains("\"Destination\""));
    }
    #[test]
    fn extract_windows_path_on_linux_host() {
        // Windows 路径在 Linux 宿主上亦能正确提取 parent（M-02 分隔符无关回归）
        let s = r"C:\SIE\WebApiHost\WebApiHost.exe";
        assert_eq!(extract_real_path(s), r"C:\SIE\WebApiHost");
        let s2 = "C:/SIE/WebApiHost/WebApiHost.exe";
        assert_eq!(extract_real_path(s2), "C:/SIE/WebApiHost");
    }
}
