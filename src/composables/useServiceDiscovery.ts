import { ref } from 'vue';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { cmdInvoke } from '@/utils/command';
import { useDiscoveryPrefixDb } from '@/database/discoveryPrefix';

type DiscoveryProgressPayload = {
  stage: string;
  index: number;
  total: number;
  label: string;
  found: number;
};

export function useServiceDiscovery() {
  const prefixes = ref<DiscoveryPrefix[]>([]);
  const scanning = ref(false);
  const results = ref<DiscoveryItem[]>([]);
  const error = ref<string | null>(null);
  // 识别进度文案（扫描前缀/容器时显示）
  const progress = ref('');
  // 本次远端扫描是否被手动停止
  const stopped = ref(false);

  const loadPrefixes = async () => {
    const db = useDiscoveryPrefixDb();
    await db.seedDefaults();
    const r = await db.getPrefixes();
    prefixes.value = (r.data || []).filter((p) => p.enabled === 1);
  };

  const scanLocal = async () => {
    scanning.value = true;
    error.value = null;
    results.value = [];
    try {
      const ps = prefixes.value.map((p) => p.prefix);
      const r = await cmdInvoke<DiscoveryItem[]>('discover_local_services', { prefixes: ps });
      if (r.code === 0) results.value = r.data || [];
      else error.value = r.msg;
    } catch (e: any) {
      error.value = e.message;
    } finally {
      scanning.value = false;
    }
    return results.value;
  };

  /**
   * 扫描单台远端服务器,返回结果与错误,不写共享状态
   * 供多选多台逐台扫描(每台一份结果)使用
   */
  const scanRemoteOne = async (server: {
    ip: string;
    port?: number;
    account: string;
    pwd: string;
    os?: number; // 服务环境：1=Windows，2=Docker；未传则两者都探测
  }): Promise<{ items: DiscoveryItem[]; error: string | null; cancelled: boolean }> => {
    const ps = prefixes.value.map((p) => p.prefix);
    // 兼容旧调用：未传 port 时沿用调用方传入的字符串（可能已自带端口）
    const target = server.port ? `${server.ip}:${server.port}` : server.ip;
    let unlistenProgress: UnlistenFn | null = null;
    try {
      progress.value = '';
      // 复位服务发现取消标记，避免上次停止残留
      await cmdInvoke('cancel_service_discovery', { cancel: false });
      unlistenProgress = await listen<DiscoveryProgressPayload>(
        'service-discovery-progress',
        (event) => {
          const payload = event.payload;
          if (!payload) return;
          if (payload.stage === 'docker') {
            progress.value =
              payload.total > 1
                ? `识别 Docker 容器 ${payload.index}/${payload.total}：${payload.label}`
                : '识别 Docker 容器…';
          } else {
            progress.value = '正在查询全部服务…';
          }
        }
      );
      // 按服务环境分发：Docker(2) 只探测容器，Windows(1) 只探测 Windows 服务
      const tasks: Promise<DataResultType<DiscoveryScanResult>>[] = [];
      if (server.os !== 2) {
        tasks.push(
          cmdInvoke<DiscoveryScanResult>('discover_remote_windows_services', {
            username: server.account,
            password: server.pwd,
            server: target,
            prefixes: ps,
          })
        );
      }
      if (server.os !== 1) {
        tasks.push(
          cmdInvoke<DiscoveryScanResult>('discover_remote_docker_containers', {
            username: server.account,
            password: server.pwd,
            server: target,
            prefixes: ps,
          })
        );
      }
      const responses = await Promise.all(tasks);
      const items: DiscoveryItem[] = [];
      const failures: string[] = [];
      let cancelled = false;
      for (const r of responses) {
        if (r.code === 0 && r.data) {
          items.push(...(r.data.items || []));
          if (r.data.cancelled) cancelled = true;
        } else {
          failures.push(r.msg || '');
        }
      }
      // 仅当全部失败时才视为整体失败（部分失败时保留成功侧结果）
      const err =
        failures.length === responses.length && failures.length > 0
          ? failures.find(Boolean) || '扫描失败'
          : null;
      return { items, error: err, cancelled };
    } catch (e: any) {
      return { items: [], error: e?.message ?? String(e), cancelled: false };
    } finally {
      progress.value = '';
      if (unlistenProgress) unlistenProgress();
      // 扫描结束复位取消标记，避免残留影响下次识别
      await cmdInvoke('cancel_service_discovery', { cancel: false });
    }
  };

  const scanRemote = async (server: {
    ip: string;
    port?: number;
    account: string;
    pwd: string;
    os?: number;
  }) => {
    scanning.value = true;
    error.value = null;
    results.value = [];
    stopped.value = false;
    try {
      const r = await scanRemoteOne(server);
      results.value = r.items;
      // 手动停止不算错误，已识别条目仍返回给调用方
      stopped.value = r.cancelled;
      error.value = r.cancelled ? null : r.error;
    } finally {
      scanning.value = false;
    }
    return results.value;
  };

  return {
    prefixes,
    scanning,
    results,
    error,
    progress,
    stopped,
    loadPrefixes,
    scanLocal,
    scanRemote,
    scanRemoteOne,
  };
}
