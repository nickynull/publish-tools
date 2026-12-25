<template>
  <div class="server-container layout-padding">
    <el-card shadow="hover" class="mb15">
      <div class="server-search">
        <el-row :gutter="15">
          <el-col :span="6">
            <el-input
              size="default"
              v-model="state.tableData.param.name"
              placeholder="请输入服务器名称"
              clearable
            >
            </el-input>
          </el-col>
          <el-col :span="8">
            <el-select
              multiple
              filterable
              clearable
              collapse-tags
              collapse-tags-tooltip
              placeholder="不筛选所属项目"
              size="default"
              v-model="state.tableData.param.projectId"
              :value-on-clear="[]"
              @change="onSearch"
            >
              <el-option label="全部项目" :value="NULL_PROJECT_FILTER" />
              <el-option
                v-for="project in projectList"
                :key="project.id"
                :label="project.name"
                :value="project.id"
              />
            </el-select>
          </el-col>
          <el-col :span="8">
            <el-button size="default" type="primary" class="ml10" @click="onSearch">
              <el-icon>
                <ele-Search />
              </el-icon>
              查询
            </el-button>
            <el-button size="default" class="ml10" @click="onReset">
              <el-icon>
                <ele-RefreshLeft />
              </el-icon>
              重置
            </el-button>
          </el-col>
        </el-row>
      </div>
    </el-card>
    <el-card shadow="hover" class="layout-padding-auto">
      <template #header>
        <el-button size="default" type="success" @click="onOpenAddServer('add')">
          <el-icon>
            <ele-Plus />
          </el-icon>
          新增
        </el-button>
        <el-button size="default" @click="onOpenSSH()">
          SSH安装&nbsp;&nbsp;
          <el-icon>
            <QuestionFilled />
          </el-icon>
        </el-button>
        <el-button size="default" type="primary" :loading="discoveryScanning" @click="onScanLocal">
          {{ $t('message.discovery.scanLocal') }}
        </el-button>
        <el-button size="default" type="warning" :loading="discoveryScanning" @click="onScanRemote">
          {{ $t('message.discovery.scanRemote') }}
        </el-button>
        <el-button size="default" type="primary" plain @click="onSyncFromSshMcp">
          从 SSH MCP 同步
        </el-button>
        <el-button size="default" type="danger" :disabled="selectedRows.length === 0" @click="onBatchDel">
          <el-icon>
            <ele-Delete />
          </el-icon>
          批量删除
        </el-button>
      </template>
      <el-table
        ref="tableRef"
        :data="state.tableData.data"
        v-loading="state.tableData.loading"
        style="width: 100%"
        @selection-change="handleSelectionChange"
        @sort-change="onSortChange"
      >
        <el-table-column type="selection" width="50" />
        <el-table-column fixed type="index" label="序号" width="60" />
        <el-table-column prop="name" label="服务器名称" width="180" sortable="custom" />
        <el-table-column prop="os" label="服务环境" width="120" sortable="custom">
          <template #default="scope">
            {{ displayOs(scope.row.os) }}
          </template>
        </el-table-column>
        <el-table-column prop="ip" label="IP地址" width="150" sortable="custom" />
        <el-table-column prop="account" label="登录账户" width="120" sortable="custom" />
        <el-table-column prop="port" label="SSH端口" width="120" sortable="custom" />
        <!-- <el-table-column prop="pwd" label="登录密码" width="120" /> -->
        <el-table-column prop="projectName" label="所属项目名称" width="200" sortable="custom">
          <template #default="scope">
            {{ scope.row.projectName ?? "全部项目" }}
          </template>
        </el-table-column>
        <el-table-column
          prop="description"
          label="描述"
          min-width="260"
          show-overflow-tooltip
        />
        <el-table-column label="操作" width="230" fixed="right">
          <template #default="scope">
            <el-button size="small" text type="success" @click="onCopyServer(scope.row)"
              >复制新增</el-button
            >
            <el-button
              size="small"
              text
              type="warning"
              @click="onOpenEditServer('edit', scope.row)"
              >修改</el-button
            >
            <el-button size="small" text type="danger" @click="onRowDel(scope.row)"
              >删除</el-button
            >
            <el-button size="small" text type="info" @click="onInvokeCommand(scope.row)"
              >执行命令</el-button
            >
            <el-button
              size="small"
              text
              type="primary"
              :loading="scope.row.loading === true"
              @click="onTestConnect(scope.row)"
              >{{ !scope.row.loading ? "测试" : "连接中" }}</el-button
            >
            <el-button size="small" text type="primary" @click="onOpenFileManage(scope.row)"
              >文件管理</el-button
            >
            <el-button size="small" text type="primary" @click="onViewLog(scope.row)"
              >日志</el-button
            >
            <el-dropdown
              class="log-dropdown"
              trigger="click"
              @command="(type: any) => onDownloadLog(scope.row, type)"
            >
              <el-button size="small" text type="primary">下载日志</el-button>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item v-for="opt in logOptions" :key="opt.type" :command="opt.type">
                    {{ opt.label }}
                  </el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
          </template>
        </el-table-column>
      </el-table>
      <el-pagination
        @size-change="onHandleSizeChange"
        @current-change="onHandleCurrentChange"
        class="mt15"
        v-model:current-page="state.tableData.currentPage"
        background
        v-model:page-size="state.tableData.param.maxResultCount"
        layout="total, sizes, prev, pager, next, jumper"
        :total="state.tableData.total"
      >
      </el-pagination>
    </el-card>
    <server-dialog ref="serverDialogRef" @refresh="getTableData()" />
    <server-log-dialog ref="serverLogDialogRef" />

    <!-- 服务发现结果抽屉 -->
    <el-drawer
      v-model="discoveryDrawerVisible"
      :title="discoveryDrawerTitle"
      direction="rtl"
      size="520px"
      :close-on-click-modal="false"
    >
      <div v-loading="discoveryScanning">
        <el-alert
          v-if="discoveryError"
          :title="discoveryError"
          type="error"
          show-icon
          :closable="false"
          style="margin-bottom: 12px"
        />
        <!-- 远端服务器选择（仅远端模式且有服务器时展示） -->
        <div v-if="currentScanMode === 'remote' && state.tableData.data.length > 0" style="margin-bottom: 12px">
          <el-select
            v-model="selectedRemoteServerId"
            placeholder="请选择要扫描的远端服务器"
            size="small"
            style="width: 100%"
            @change="onScanRemote"
          >
            <el-option
              v-for="srv in state.tableData.data"
              :key="srv.id"
              :label="`${srv.name} (${srv.ip})`"
              :value="srv.id"
            />
          </el-select>
        </div>

        <template v-if="!discoveryScanning && discoveryResults.length === 0">
          <el-empty :description="$t('message.discovery.noResult')" />
          <div style="text-align: center; margin-top: 8px">
            <el-button type="primary" size="small" @click="onGoSettings">
              {{ $t('message.discovery.goSetting') }}
            </el-button>
          </div>
        </template>

        <div v-else class="discovery-cards">
          <el-card
            v-for="(item, idx) in discoveryResults"
            :key="`${item.serviceName}-${idx}`"
            shadow="never"
            style="margin-bottom: 10px"
          >
            <div style="display: flex; align-items: flex-start; gap: 8px">
              <el-checkbox
                :model-value="isDiscoverySelected(idx)"
                @change="(val: boolean) => toggleDiscoverySelected(idx, val)"
              />
              <div style="flex: 1; min-width: 0">
                <div style="font-weight: 600; word-break: break-all">{{ item.serviceName }}</div>
                <div v-if="item.displayName && item.displayName !== item.serviceName" style="font-size: 12px; color: var(--el-text-color-secondary)">{{ item.displayName }}</div>
                <div style="margin-top: 6px; font-size: 12px">
                  <span style="color: var(--el-text-color-secondary)">{{ $t('message.discovery.suggestedPath') }}：</span>
                  <span v-if="item.suggestedPublishPath" style="word-break: break-all">{{ item.suggestedPublishPath }}</span>
                  <span v-else style="word-break: break-all">{{ item.rawPath || '—' }}</span>
                  <el-tag v-if="!item.suggestedPublishPath" type="warning" size="small" style="margin-left: 6px">容器未挂载宿主机目录，请手动填写</el-tag>
                </div>
                <div style="margin-top: 4px">
                  <el-tag size="small" :type="item.source === 'docker' ? 'success' : 'info'">{{ item.source }}</el-tag>
                  <span v-if="item.image" style="margin-left: 6px; font-size: 12px; color: var(--el-text-color-secondary); word-break: break-all">{{ item.image }}</span>
                </div>
              </div>
            </div>
          </el-card>
        </div>
      </div>
      <template #footer>
        <div style="display: flex; justify-content: space-between; align-items: center">
          <span style="font-size: 12px; color: var(--el-text-color-secondary)">已选 {{ selectedDiscoveryKeys.length }} 项</span>
          <div>
            <el-button @click="discoveryDrawerVisible = false">关闭</el-button>
            <el-button type="primary" :disabled="selectedDiscoveryKeys.length === 0" :loading="importing" @click="onConfirmImport">
              {{ $t('message.discovery.confirmImport') }}
            </el-button>
          </div>
        </div>
      </template>
    </el-drawer>

    <!-- 远程命令执行状态条：非模态，执行期间界面仍可操作 -->
    <div v-if="remoteCmdState.running" class="remote-cmd-bar">
      <el-icon class="is-loading remote-cmd-bar__icon"><ele-Loading /></el-icon>
      <div class="remote-cmd-bar__body">
        <div class="remote-cmd-bar__title">正在执行命令：{{ remoteCmdState.serverName }}</div>
        <div class="remote-cmd-bar__desc">{{ remoteCmdState.commandSummary }}</div>
      </div>
      <el-button
        size="small"
        type="danger"
        plain
        :loading="remoteCmdState.terminating"
        @click="onTerminateRemoteCmd"
      >
        终止执行
      </el-button>
    </div>
  </div>
</template>

<script setup lang="ts" name="server">
import { ref, reactive, onBeforeMount, onMounted, defineAsyncComponent, computed } from "vue";
import { useRouter } from "vue-router";
import { cmdInvoke } from "@/utils/command";
import { ElMessage, ElMessageBox, ElLoading } from "element-plus";
import { QuestionFilled } from "@element-plus/icons-vue";
import _ from "lodash";
import { useProjectDb } from "@/database/project/index";
import { useServerDb } from "@/database/servers/index";
import { displayOs } from "@/utils/other";
import { save } from "@tauri-apps/plugin-dialog";
import { formatDate } from "@/utils/formatTime";
import {
  buildLogFileName,
  buildRemoteLogExistsCommand,
  getServerLogOption,
  resolveServerLogTarget,
  type ServerLogType,
} from "@/utils/serverLog";
import { useServiceDiscovery } from "@/composables/useServiceDiscovery";
import { Session } from "@/utils/storage";
import { syncServersFromSshMcp, getUnmanagedServerCount, type SshMcpSyncResult } from "@/database/servers/sshMcpSync";
import { loadPublishSettings } from "@/utils/publishSettings";

// 引入服务器数据库
const serverDb = useServerDb();
const projectDb = useProjectDb();

/** 文件管理页签的路由路径（与 route.ts 的 /server/file 一致） */
const FILE_MANAGE_PATH = "/server/file";

// 引入组件
const router = useRouter();
const serverDialogRef = ref();
const ServerDialog = defineAsyncComponent(
  () => import("@/views/servers/components/serverDialog.vue")
);
const serverLogDialogRef = ref();
const ServerLogDialog = defineAsyncComponent(
  () => import("@/views/servers/components/serverLogDialog.vue")
);

// 项目信息
const projectList = ref<RowProjectType[]>();

// ============ 列排序（el-table sort-change → SQL ORDER BY） ============
// 排序列白名单：只允许映射表内的 prop 参与排序拼装，防 SQL 注入
const SORT_COLUMN_MAP: Record<string, string> = {
  name: "ts.name",
  os: "ts.os",
  ip: "ts.ip",
  account: "ts.account",
  port: "ts.port",
  projectName: "tp.name",
};
/** 默认排序（取消排序/非法 prop 时回落） */
const DEFAULT_SORTING = "ts.id DESC";

// 所属项目筛选：空数组 = 不筛选（全部数据）；-1 = 「全部项目」（project_id is null）的服务器
const NULL_PROJECT_FILTER = -1;

// 服务器状态
const tableRef = ref();
const state = reactive<ServerState>({
  tableData: {
    data: [],
    total: 0,
    loading: false,
    currentPage: 1,
    param: {
      projectId: [] as number[],
      name: null,
      sorting: DEFAULT_SORTING,
      skipCount: 0,
      maxResultCount: 10,
    },
  },
});

// 列头排序变化：升/降序映射为白名单列的 ORDER BY 后回查；取消排序回落默认
const onSortChange = async ({ prop, order }: { prop: string; order: string | null }) => {
  const column = order ? SORT_COLUMN_MAP[prop] : undefined;
  const nextSorting = column
    ? `${column} ${order === "ascending" ? "ASC" : "DESC"}`
    : DEFAULT_SORTING;
  // 排序未变化（如 clearSort 回调）不重复查询
  if (nextSorting === state.tableData.param.sorting) return;
  state.tableData.param.sorting = nextSorting;
  await getTableData();
};

// 服务发现
const {
  scanning: discoveryScanning,
  results: discoveryResults,
  error: discoveryError,
  loadPrefixes: loadDiscoveryPrefixes,
  scanLocal: doScanLocal,
  scanRemote: doScanRemote,
} = useServiceDiscovery();
const currentScanMode = ref<'local' | 'remote'>('local');
const discoveryDrawerVisible = ref(false);
const discoveryDrawerTitle = computed(() => (currentScanMode.value === 'remote' ? '远端发现结果' : '本机发现结果'));
const selectedDiscoveryKeys = ref<number[]>([]);
const selectedRemoteServerId = ref<number | null>(null);
const importing = ref(false);

const isDiscoverySelected = (idx: number) => selectedDiscoveryKeys.value.includes(idx);
const toggleDiscoverySelected = (idx: number, val: boolean) => {
  if (val) {
    if (!selectedDiscoveryKeys.value.includes(idx)) selectedDiscoveryKeys.value.push(idx);
  } else {
    selectedDiscoveryKeys.value = selectedDiscoveryKeys.value.filter((v) => v !== idx);
  }
};

const onGoSettings = () => {
  discoveryDrawerVisible.value = false;
  router.push({ path: "/settings" });
};

const onScanLocal = async () => {
  currentScanMode.value = 'local';
  selectedDiscoveryKeys.value = [];
  discoveryDrawerVisible.value = true;
  await loadDiscoveryPrefixes();
  await doScanLocal();
};

const onScanRemote = async () => {
  currentScanMode.value = 'remote';
  // 若已在抽屉内切换服务器，仅重扫
  if (selectedRemoteServerId.value == null && state.tableData.data.length === 1) {
    selectedRemoteServerId.value = state.tableData.data[0].id as number;
  }
  if (state.tableData.data.length === 0) {
    ElMessage.warning("暂无服务器，请先新增服务器");
    return;
  }
  let target: RowServerType | undefined;
  if (selectedRemoteServerId.value != null) {
    target = state.tableData.data.find((s) => s.id === selectedRemoteServerId.value);
  }
  if (!target) {
    // 首次点击且多台服务器时：打开抽屉让用户选择
    selectedDiscoveryKeys.value = [];
    discoveryResults.value = [];
    discoveryError.value = null;
    discoveryDrawerVisible.value = true;
    await loadDiscoveryPrefixes();
    return;
  }
  selectedDiscoveryKeys.value = [];
  discoveryDrawerVisible.value = true;
  await loadDiscoveryPrefixes();
  await doScanRemote({ ip: target.ip, port: target.port, account: target.account, pwd: target.pwd, os: target.os });
};

const onConfirmImport = async () => {
  if (selectedDiscoveryKeys.value.length === 0) {
    ElMessage.warning("请先勾选要导入的服务");
    return;
  }
  importing.value = true;
  let success = 0;
  const failedItems: string[] = [];
  const failMessages: string[] = [];
  // 导入时归属项目：从多选筛选里取第一个真实项目 ID，忽略「全部项目」哨兵值
  const filterProjectId = state.tableData.param.projectId;
  const pickedProjectId = Array.isArray(filterProjectId)
    ? filterProjectId.find((id) => typeof id === "number" && id > 0)
    : typeof filterProjectId === "number" && filterProjectId > 0
      ? filterProjectId
      : undefined;
  const importProjectId = pickedProjectId ?? projectList.value?.[0]?.id ?? null;
  for (const idx of selectedDiscoveryKeys.value) {
    const item = discoveryResults.value[idx];
    if (!item) continue;
    // description 附 suggestedPublishPath，真实发布路径由工作台写入 t_app_config.config_items_json
    const desc = item.suggestedPublishPath ? `建议发布目录: ${item.suggestedPublishPath}` : `WorkingDir: ${item.rawPath || ''}（容器未挂载宿主机目录，请手动填写）`;
    const row: RowServerType = {
      id: null,
      projectId: importProjectId,
      projectName: null,
      name: item.serviceName,
      os: item.source === 'docker' ? 2 : 1,
      ip: "",
      port: 22,
      account: "",
      pwd: "",
      description: desc,
    } as RowServerType;
    const r = await serverDb.insertServer(row);
    if (r.code === 0) success++;
    else {
      failedItems.push(item.serviceName);
      failMessages.push(r.msg || "导入失败");
    }
  }
  importing.value = false;
  const distinctMsgs = [...new Set(failMessages)];
  const failSummary = distinctMsgs.join("；");
  if (success > 0 && failedItems.length === 0) {
    ElMessage.success(`已导入 ${success} 条`);
    discoveryDrawerVisible.value = false;
    selectedDiscoveryKeys.value = [];
    await getTableData();
    try {
      await ElMessageBox.confirm(
        `已导入 ${success} 条服务器，IP/账号/端口为空，暂不可连接。请在列表中编辑补录连接信息后再测试连接。`,
        "导入完成",
        { confirmButtonText: "知道了", cancelButtonText: "关闭", type: "warning", distinguishCancelAndClose: true }
      );
    } catch {
      // 用户关闭弹窗，无需处理
    }
  } else if (success > 0 && failedItems.length > 0) {
    ElMessage.warning(`已导入 ${success} 条，失败 ${failedItems.length} 条：${failedItems.join("、")}（${failSummary}）`);
    discoveryDrawerVisible.value = false;
    selectedDiscoveryKeys.value = [];
    await getTableData();
    try {
      await ElMessageBox.confirm(
        `已导入 ${success} 条，另有 ${failedItems.length} 条失败（${failedItems.join("、")}）。成功导入的服务器 IP/账号仍为空，请编辑补录后再测试连接。`,
        "部分导入成功",
        { confirmButtonText: "知道了", cancelButtonText: "关闭", type: "warning", distinguishCancelAndClose: true }
      );
    } catch {
      // 用户关闭弹窗，无需处理
    }
  } else if (failedItems.length > 0) {
    ElMessage.error(`导入失败 ${failedItems.length} 条：${failedItems.join("、")}（${failSummary}）`);
  }
};

// 测试连接
const onTestConnect = async (row: RowServerType) => {
  // const loading = ElLoading.service({
  //   lock: true,
  //   text: "正在连接，请稍等...",
  //   background: "rgba(0, 0, 0, 0)",
  // });
  row.loading = true;
  const serverConnectionResult = await cmdInvoke("server_connection", {
    username: row.account,
    password: row.pwd,
    server: `${row.ip}:${row.port}`,
  });
  row.loading = false;
  if (serverConnectionResult.code !== 0) {
    ElMessageBox.alert(`【${row.ip}】${serverConnectionResult.data}`, "异常", {
      confirmButtonText: "知道了",
    });
    return false;
  }

  // Windows 改用 PowerShell 原生 Expand-Archive / Compress-Archive，无需 tar；
  // Docker 仍检测 zip 命令
  const serverOs = displayOs(row.os);
  if (serverOs === "Docker") {
    const validationResult = await validateLinuxZip(row);
    if (!validationResult) {
      return false;
    }
  }

  ElMessage.success(`【${row.ip}】连接成功！`);
  return true;
};

// 验证Linux服务器是否安装zip命令
const validateLinuxZip = async (server: RowServerType) => {
  const execTarResult = await cmdInvoke("execute_remote_command", {
    username: server.account,
    password: server.pwd,
    server: `${server.ip}:${server.port}`,
    command: `zip --version`,
  });
  if (execTarResult.code !== 0) {
    ElMessageBox.alert(
      "该服务器未检查到zip命令，建议安装(否则会影响备份/还原功能的正常使用)：<a href='https://www.rpmfind.net/linux/rpm2html/search.php?query=zip&submit=Search+...&system=&arch=' target='_blank'>Zip</a> 。",
      "异常",
      {
        confirmButtonText: "知道了",
        dangerouslyUseHTMLString: true,
      }
    );
    return false;
  }
  return true;
};

// 复制新增服务器
const onCopyServer = async (row: RowServerType) => {
  const newRow = _.cloneDeep(row);
  newRow.name = `${newRow.name}-复制`;
  let insertResult = await serverDb.insertServer(newRow);
  if (insertResult.code === 0) {
    ElMessage.success("添加成功！");
    await getTableData();
  } else {
    ElMessage.error(insertResult.msg);
  }
};

// 远程命令执行状态（非模态浮动条，执行期间界面仍可操作）
const remoteCmdState = reactive({
  running: false,
  terminating: false,
  serverName: "",
  commandSummary: "",
});

// 人工提前终止正在执行的远程命令
const onTerminateRemoteCmd = async () => {
  if (!remoteCmdState.running || remoteCmdState.terminating) return;
  remoteCmdState.terminating = true;
  remoteCmdState.commandSummary = "正在终止远端命令…";
  await cmdInvoke("cancel_remote_command", { cancel: true });
};

// 执行命令
const onInvokeCommand = (row: RowServerType) => {
  if (remoteCmdState.running) {
    ElMessage.warning("已有命令正在执行，请先等待完成或点击「终止执行」");
    return;
  }
  ElMessageBox.prompt("请输入要执行的命令", "远程命令", {
    confirmButtonText: "执行",
    cancelButtonText: "取消",
    inputType: "textarea",
    customClass: "remote-command-dialog",
  })
    .then(async ({ value }) => {
      if (!value) {
        ElMessage.info("未输入要执行的命令，已自动取消！");
        return false;
      }
      const commandText = value.trim().replace(/\s+/g, " ");
      remoteCmdState.serverName = `${row.name} (${row.ip})`;
      remoteCmdState.commandSummary =
        commandText.length > 80 ? `${commandText.slice(0, 80)}…` : commandText;
      remoteCmdState.running = true;
      remoteCmdState.terminating = false;
      let terminated = false;
      let execRemoteCmdResult: DataResultType<string> | undefined;
      try {
        // 复位独立取消标记，避免上一次终止的残留影响本次执行
        await cmdInvoke("cancel_remote_command", { cancel: false });
        execRemoteCmdResult = await cmdInvoke<string>("execute_remote_command", {
          username: row.account,
          password: row.pwd,
          server: `${row.ip}:${row.port}`,
          command: value,
          cancellable: true,
          retryCount: 1,
        });
      } finally {
        terminated = remoteCmdState.terminating;
        remoteCmdState.running = false;
        remoteCmdState.terminating = false;
        await cmdInvoke("cancel_remote_command", { cancel: false });
      }
      if (terminated) {
        ElMessage.info("已手动停止");
        return false;
      }
      if (!execRemoteCmdResult) return false;
      if (execRemoteCmdResult.code === 0) {
        const output = String(execRemoteCmdResult.data ?? "").trim();
        if (output) {
          ElMessageBox.alert(output, "执行成功", {
            confirmButtonText: "知道了",
          });
        } else {
          ElMessage.success("执行成功！");
        }
        return;
      }
      ElMessageBox.alert(execRemoteCmdResult.data, "执行异常", {
        confirmButtonText: "知道了",
      });
    })
    .catch(() => {
      console.warn("已取消");
    });
};

// ============ 服务器日志（查看 / 下载） ============
// 四类操作日志由 STEP 发布流程写入服务器，路径取自服务器的服务备份路径 / 程序集暂存路径
// 查看：统一收进日志窗口（按页签查看，页签内可下载当前页签的完整日志文件）
// 下载：保留表格行的下载下拉，行为与菜单顺序都不变
/** 下载下拉菜单顺序（沿用改造前顺序，与日志窗口页签顺序无关） */
const LOG_DOWNLOAD_ORDER: ServerLogType[] = ["backup", "restore", "upload", "publish"];
const logOptions = LOG_DOWNLOAD_ORDER.map((type) => getServerLogOption(type));

// 查看日志：打开日志窗口（默认「发布」页签，其余页签激活时才加载）
const onViewLog = (row: RowServerType) => {
  serverLogDialogRef.value?.openDialog(row);
};

// 文件管理：打开该服务器的文件管理页签（候选路径取自服务器的「文件管理路径」配置）
// 页签身份 = 路由 /server/file + query.serverId；同一台服务器只保留一个页签
const onOpenFileManage = (row: RowServerType) => {
  const serverId = String(row.id ?? "");
  if (!serverId) {
    ElMessage.warning("该服务器缺少 ID，无法打开文件管理");
    return;
  }
  // 已有该服务器的页签则沿用其 query（服务器改过名也不新开，保证「一台服务器一个页签」）
  const cachedTabs = Session.get("tagsViewList");
  const existTab = Array.isArray(cachedTabs)
    ? cachedTabs.find(
        (item: any) =>
          item?.path === FILE_MANAGE_PATH && String(item?.query?.serverId ?? "") === serverId
      )
    : undefined;
  const query = existTab?.query ?? { serverId, tagsViewName: `文件管理 - ${row.name}` };
  router.push({ path: FILE_MANAGE_PATH, query });
};

// 下载日志：选择本地保存路径后通过 SFTP 下载
const onDownloadLog = async (row: RowServerType, type: ServerLogType) => {
  const target = resolveServerLogTarget(row, type);
  if (!target.ok) {
    ElMessage.warning(target.message);
    return;
  }

  // 先探测远端日志是否存在，避免直接走 SFTP 得到难以理解的报错
  const existsResult = await cmdInvoke<string>("execute_remote_command", {
    username: row.account,
    password: row.pwd,
    server: `${row.ip}:${row.port}`,
    command: buildRemoteLogExistsCommand(Number(row.os), target.remotePath),
    // 探测类命令无需重试，避免 3 次等待与重试日志
    retryCount: 1,
  });
  if (existsResult.code !== 0) {
    ElMessageBox.alert(String(existsResult.data ?? "探测日志文件失败"), "异常", {
      confirmButtonText: "知道了",
    });
    return;
  }
  if (String(existsResult.data ?? "").trim() !== "1") {
    ElMessage.warning(`该服务器暂无${target.option.label}：${target.remotePath}`);
    return;
  }

  // 选择保存路径
  let localPath: string | null = null;
  try {
    localPath = await save({
      defaultPath: buildLogFileName(row.name, type, formatDate(new Date(), "YYYYmmddHHMMSS")),
      filters: [{ name: "日志文件", extensions: ["log"] }],
    });
  } catch (error) {
    console.error("打开保存对话框失败:", error);
    ElMessage.error("打开保存对话框失败");
    return;
  }
  if (!localPath) {
    ElMessage.info("您已取消保存");
    return;
  }

  const loading = ElLoading.service({
    lock: true,
    text: "正在下载日志，请稍等...",
    background: "rgba(0, 0, 0, 0)",
  });
  const downloadResult = await cmdInvoke("download_server_files", {
    username: row.account,
    password: row.pwd,
    server: `${row.ip}:${row.port}`,
    remotePaths: [target.remotePath],
    localPaths: [localPath],
  });
  loading.close();
  if (downloadResult.code !== 0) {
    ElMessage.error(`${target.option.label}下载失败：${downloadResult.data}`);
    return;
  }
  ElMessage.success(`日志已保存到：${localPath}`);
};

// 查询项目信息
const getProjectList = async () => {
  let dataResult = await projectDb.getProjectList({
    code: null,
    name: null,
    sorting: " id DESC ",
    skipCount: 0,
    maxResultCount: 1000,
  });
  if (dataResult.code !== 0) {
    ElMessage.error(dataResult.msg);
    return;
  }
  projectList.value = dataResult.data.data;
};

// 搜索
const onSearch = async () => {
  state.tableData.currentPage = 1;
  await getTableData();
};

// 重置：清空名称与所属项目（不加筛选）并恢复默认排序，随后重新查询
const onReset = async () => {
  state.tableData.param.projectId = [];
  state.tableData.param.name = null;
  state.tableData.param.sorting = DEFAULT_SORTING;
  state.tableData.currentPage = 1;
  tableRef.value?.clearSort?.();
  await getProjectList();
  await getTableData();
};

// 初始化表格数据
const getTableData = async () => {
  state.tableData.loading = true;
  state.tableData.param.skipCount =
    (state.tableData.currentPage - 1) * state.tableData.param.maxResultCount;

  let dataResult = await serverDb.getServerList(state.tableData.param);
  if (dataResult.code !== 0) {
    state.tableData.loading = false;
    ElMessage.error(dataResult.msg);
    return;
  }
  state.tableData.data = dataResult.data.data;
  state.tableData.total = dataResult.data.total;
  state.tableData.loading = false;
};

// 分页改变时触发
const onHandleSizeChange = async (val: number) => {
  state.tableData.param.maxResultCount = val;
  await getTableData();
};

// 分页改变时触发
const onHandleCurrentChange = async (val: number) => {
  state.tableData.currentPage = val;
  state.tableData.param.skipCount =
    (state.tableData.currentPage - 1) * state.tableData.param.maxResultCount;
  await getTableData();
};

// 打开SSH安装
const onOpenSSH = () => {
  router.push({ path: "/sshInstall" });
};

// ============ SSH MCP 同步 ============
const escapeHtml = (text: string): string =>
  text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

// 组装同步结果弹窗内容（分类计数 + 明细）
const buildSyncResultHtml = (r: SshMcpSyncResult): string => {
  const parts: string[] = [];
  const line = (label: string, names: string[]) =>
    `${label} ${names.length} 台${names.length > 0 ? `：${names.map(escapeHtml).join("、")}` : ""}`;
  parts.push(line("新增", r.added));
  parts.push(line("更新", r.updated));
  if (r.adopted.length > 0) parts.push(line("关联本地同机服务器并纳管", r.adopted));
  if (r.uploaded.length > 0) parts.push(line("已上传到 SSH MCP", r.uploaded));
  if (r.projectsCreated.length > 0) parts.push(`新建本地项目：${r.projectsCreated.map(escapeHtml).join("、")}`);
  const skips = [...r.skipped, ...r.uploadSkipped, ...r.conflicts].map(
    (s) => `${escapeHtml(s.name)}：${escapeHtml(s.reason)}`
  );
  if (skips.length > 0) parts.push(`<b>跳过 ${skips.length} 项：</b><br/>&nbsp;&nbsp;${skips.join("<br/>&nbsp;&nbsp;")}`);
  if (r.orphans.length > 0)
    parts.push(`<b>远端已移除 ${r.orphans.length} 台（本地保留，可手动删除）：</b>${r.orphans.map(escapeHtml).join("、")}`);
  return parts.join("<br/>");
};

// 从 SSH MCP 同步（可选同时上传本地未纳管服务器，用于存量迁移）
const onSyncFromSshMcp = async () => {
  const settings = await loadPublishSettings();
  const baseUrl = settings.sshMcpUrl;
  let uploadUnmanaged = false;
  let unmanagedCount = 0;
  try {
    unmanagedCount = await getUnmanagedServerCount();
  } catch (e) {
    console.warn("统计未纳管服务器失败:", e);
  }

  if (unmanagedCount > 0) {
    try {
      await ElMessageBox.confirm(
        `检测到 <b>${unmanagedCount}</b> 台本地服务器未纳入 SSH MCP 管理，是否在同步时一并上传（首次迁移推荐）？<br/><br/>` +
          `上传位置：SSH MCP 对应项目下的「导入」环境，上传成功后这些服务器改由 SSH MCP 统一管理。<br/><br/>` +
          `同步规则：已纳管服务器将被 SSH MCP 侧配置覆盖（IP/端口/账户/密码/描述）；本地自建且未上传的服务器不受影响；远端已删除的仅在结果中提示，不删本地。`,
        "从 SSH MCP 同步",
        {
          confirmButtonText: "上传并同步",
          cancelButtonText: "仅同步",
          distinguishCancelAndClose: true,
          dangerouslyUseHTMLString: true,
          type: "info",
        }
      );
      uploadUnmanaged = true;
    } catch (action) {
      if (action === "close") return; // 点 X 完全取消；「仅同步」继续走下行
      uploadUnmanaged = false;
    }
  } else {
    try {
      await ElMessageBox.confirm(
        `将从 SSH MCP（${escapeHtml(baseUrl)}）同步服务器配置到本地。<br/>已纳管服务器会被 SSH MCP 侧配置覆盖（IP/端口/账户/密码/描述），本地自建服务器不受影响。`,
        "从 SSH MCP 同步",
        {
          confirmButtonText: "开始同步",
          cancelButtonText: "取消",
          dangerouslyUseHTMLString: true,
          type: "info",
        }
      );
    } catch {
      return;
    }
  }

  const loading = ElLoading.service({
    lock: true,
    text: "正在同步，请稍等...",
    background: "rgba(0, 0, 0, 0)",
  });
  let result: SshMcpSyncResult;
  try {
    result = await syncServersFromSshMcp(baseUrl, { uploadUnmanaged });
  } finally {
    loading.close();
  }

  if (!result.ok) {
    ElMessage.error(result.message);
    return;
  }
  await getTableData();
  await getProjectList(); // 同步可能新建了本地项目
  ElMessageBox.alert(buildSyncResultHtml(result), "同步结果", {
    confirmButtonText: "知道了",
    dangerouslyUseHTMLString: true,
  });
};

// 打开新增项目弹窗
const onOpenAddServer = (type: string) => {
  serverDialogRef.value.openDialog(type, null);
};

// 打开修改项目弹窗
const onOpenEditServer = (type: string, row: RowServerType) => {
  serverDialogRef.value.openDialog(type, row);
};

// 多选
const selectedRows = ref<RowServerType[]>([]);

const handleSelectionChange = (rows: RowServerType[]) => {
  selectedRows.value = rows;
};

// 删除项目
const onRowDel = (row: RowServerType) => {
  ElMessageBox.confirm(`此操作将永久删除服务器：“${row.name}”，是否确认?`, "提示", {
    confirmButtonText: "确认",
    cancelButtonText: "取消",
    type: "warning",
  }).then(async () => {
    let dataResult = await serverDb.deleteServer(Number(row.id));
    if (dataResult.code !== 0) {
      ElMessage.error(dataResult.msg);
      return;
    }
    await getTableData();
    ElMessage.success("删除成功");
  });
};

// 批量删除
const onBatchDel = () => {
  const names = selectedRows.value.map((r) => r.name).join("、");
  ElMessageBox.confirm(
    `此操作将永久删除以下服务器：【${names}】，是否确认?`,
    "批量删除",
    {
      confirmButtonText: "确认",
      cancelButtonText: "取消",
      type: "warning",
    }
  ).then(async () => {
    const ids = selectedRows.value.map((r) => Number(r.id));
    const failedIds = new Array<number>();
    for (const id of ids) {
      const deleteResult = await serverDb.deleteServer(id);
      if (deleteResult.code !== 0) failedIds.push(id);
    }
    selectedRows.value = [];
    await getTableData();
    if (failedIds.length > 0) {
      ElMessage.error(`批量删除完成，失败 ${failedIds.length} 条（ID：${failedIds.join("、")}）`);
    } else {
      ElMessage.success("批量删除成功");
    }
  });
};

onBeforeMount(async () => {
  await getProjectList();
});

onMounted(async () => {
  await getTableData();
});
</script>

<style scoped lang="scss">
.server-container {
  :deep(.el-card__body) {
    display: flex;
    flex-direction: column;
    flex: 1;
    overflow: auto;
    .el-table {
      flex: 1;
    }
  }
  // 表格操作列内的日志下载下拉：与相邻文字按钮间距对齐 el-button + el-button 的 12px
  .log-dropdown {
    margin-left: 12px;
    vertical-align: middle;
  }
}
.remote-cmd-bar {
  position: fixed;
  right: 24px;
  bottom: 24px;
  z-index: 1900;
  display: flex;
  align-items: center;
  gap: 12px;
  width: 420px;
  max-width: calc(100vw - 48px);
  padding: 12px 16px;
  border: 1px solid var(--el-border-color);
  border-radius: 8px;
  background: var(--el-bg-color-overlay);
  box-shadow: var(--el-box-shadow-light);
  color: var(--el-text-color-primary);
  .remote-cmd-bar__icon {
    flex-shrink: 0;
    font-size: 20px;
    color: var(--el-color-primary);
  }
  .remote-cmd-bar__body {
    flex: 1;
    min-width: 0;
  }
  .remote-cmd-bar__title {
    font-size: 13px;
    font-weight: 600;
  }
  .remote-cmd-bar__desc {
    margin-top: 4px;
    font-size: 12px;
    color: var(--el-text-color-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
}
</style>
