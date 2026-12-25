<template>
    <div class="server-container">
        <el-dialog :title="state.dialog.title" v-model="state.dialog.show" :close-on-click-modal="false"
            modal-class="server-dialog" draggable width="1080px">
            <el-form ref="serverDialogFormRef" :model="state.ruleForm" :rules="formRules" size="default"
                label-width="8rem">
                <el-row :gutter="10">
                    <el-col :span="24" class="mb20">
                        <el-form-item label="服务器名称" prop="name">
                            <el-input v-model="state.ruleForm.name" placeholder="请输入服务器名称" maxlength="50"
                                clearable></el-input>
                        </el-form-item>
                    </el-col>
                    <el-col :span="12" class="mb20">
                        <el-form-item label="IP" prop="ip">
                            <el-input v-model="state.ruleForm.ip" placeholder="请输入IP地址" maxlength="20"
                                clearable></el-input>
                        </el-form-item>
                    </el-col>
                    <el-col :span="12" class="mb20">
                        <el-form-item label="SSH端口" prop="port">
                            <el-input v-model="state.ruleForm.port" placeholder="请输入SSH端口" maxlength="5" clearable
                                @input="
                                    state.ruleForm.port = Number(
                                        verifiyNumberInteger(String(state.ruleForm.port))
                                    )
                                    "></el-input>
                        </el-form-item>
                    </el-col>
                    <el-col :span="12" class="mb20">
                        <el-form-item label="账号" prop="account">
                            <el-input v-model="state.ruleForm.account" placeholder="请输入账号" maxlength="30"
                                clearable></el-input>
                        </el-form-item>
                    </el-col>
                    <el-col :span="12" class="mb20">
                        <el-form-item label="密码" prop="account">
                            <el-input type="password" show-password v-model="state.ruleForm.pwd" placeholder="请输入密码"
                                maxlength="50"></el-input>
                        </el-form-item>
                    </el-col>
                    <el-col :span="12" class="mb20">
                        <el-form-item label="服务环境" prop="os">
                            <el-select v-model="state.ruleForm.os" placeholder="请选择服务环境">
                                <el-option label="Windows" :value="1" />
                                <el-option label="Docker" :value="2" />
                            </el-select>
                        </el-form-item>
                    </el-col>
                    <el-col :span="12" class="mb20">
                        <el-form-item label="所属项目" prop="projectId">
                            <el-select filterable placeholder="请选择所属项目" size="default"
                                v-model="state.ruleForm.projectId">
                                <el-option label="全部项目" :value="0" />
                                <el-option v-for="project in projectList" :key="project.id" :label="project.name"
                                    :value="project.id" />
                            </el-select>
                        </el-form-item>
                    </el-col>
                     <el-col :span="24" class="mb20">
                        <el-form-item label="描述" prop="description">
                            <el-input type="textarea" v-model="state.ruleForm.description" rows="3"
                                placeholder="请输入描述内容…" maxlength="150" show-word-limit clearable></el-input>
                        </el-form-item>
                    </el-col>
                    <el-col :span="24" class="mb20">
                        <el-form-item label="服务备份路径" prop="serviceBackupPath">
                            <el-input v-model="state.ruleForm.serviceBackupPath"
                                placeholder="用于存放备份文件的目录，如 /backup 或 D:\backup（选填）" maxlength="200"
                                clearable></el-input>
                        </el-form-item>
                    </el-col>
                    <el-col :span="24" class="mb20">
                        <el-form-item label="程序集暂存路径" prop="assemblyStagingPath">
                            <el-input v-model="state.ruleForm.assemblyStagingPath"
                                placeholder="用于存放将要发布的程序集的目录，如 /staging 或 D:\staging（选填）" maxlength="200"
                                clearable></el-input>
                        </el-form-item>
                    </el-col>
                    <el-col :span="24" class="mb20">
                        <el-form-item label="服务路径">
                            <div class="default-server-paths">
                                <div class="default-server-path-item"
                                    v-for="(pathItem, pathIndex) in defaultServerPaths" :key="pathIndex">
                                    <el-icon title="移除" color="#F56C6C" :size="20" class="path-remove"
                                        @click="removeDefaultServerPath(pathIndex)">
                                        <Remove />
                                    </el-icon>
                                    <el-select v-model="pathItem.serviceType" placeholder="请选择服务类型（不选则带出到所有服务）"
                                        clearable filterable class="path-type-select">
                                        <el-option v-for="type in serviceTypeOptions" :key="type" :label="type"
                                            :value="type" />
                                    </el-select>
                                    <el-input v-model="pathItem.identity" placeholder="请输入服务标识（选填）" maxlength="200"
                                        clearable>
                                        <template #prepend>服务标识</template>
                                    </el-input>
                                    <el-input v-model="pathItem.path" placeholder="请输入发布路径（选填）" maxlength="200"
                                        clearable>
                                        <template #prepend>发布路径</template>
                                    </el-input>
                                </div>
                                <div class="default-server-paths-actions">
                                    <el-icon v-if="defaultServerPaths.length < 10" title="新增" color="#A8ABB2" :size="26"
                                        @click="addDefaultServerPath">
                                        <CirclePlus />
                                    </el-icon>
                                    <el-tooltip :disabled="defaultServerPaths.length < 10"
                                        content="服务路径组最高容量为 10 组，已满，请先删除部分组后再识别" placement="top">
                                        <span>
                                            <el-button type="primary" plain size="small" :loading="discovering"
                                                :disabled="defaultServerPaths.length >= 10"
                                                @click="onDiscoverServices">
                                                识别服务
                                            </el-button>
                                        </span>
                                    </el-tooltip>
                                    <el-button v-if="discovering" type="danger" plain size="small"
                                        :loading="stoppingDiscovery" @click="onStopDiscoverServices">
                                        停止
                                    </el-button>
                                    <span class="upload-path-tip">
                                        最高容量 10 组（当前 {{ defaultServerPaths.length }} 组{{
                                            defaultServerPaths.length >= 10 ? "，已达上限" : "" }}）
                                    </span>
                                    <span v-if="discovering && discoveryProgress" class="upload-path-tip">
                                        {{ discoveryProgress }}
                                    </span>
                                </div>
                            </div>
                        </el-form-item>
                    </el-col>
                    <el-col :span="24" class="mb20">
                        <el-form-item label="文件管理路径">
                            <div class="default-server-paths">
                                <div class="default-server-path-item"
                                    v-for="(uploadPath, uploadIndex) in uploadPaths" :key="uploadIndex">
                                    <el-icon title="移除" color="#F56C6C" :size="20" class="path-remove"
                                        @click="removeUploadPath(uploadIndex)">
                                        <Remove />
                                    </el-icon>
                                    <el-input :model-value="uploadPath"
                                        @update:model-value="(value: string) => updateUploadPath(uploadIndex, value)"
                                        placeholder="请输入文件管理路径，如 D:\upload 或 /data/upload（选填）" maxlength="200"
                                        clearable></el-input>
                                </div>
                                <div class="default-server-paths-actions">
                                    <el-icon v-if="uploadPaths.length < UPLOAD_PATH_LIMIT" title="新增" color="#A8ABB2"
                                        :size="26" @click="addUploadPath">
                                        <CirclePlus />
                                    </el-icon>
                                    <el-button type="primary" plain size="small" :loading="detectingFolders"
                                        @click="onDetectFolders">
                                        识别文件夹
                                    </el-button>
                                    <span class="upload-path-tip">识别各服务发布路径下配置的子目录（在设置页维护）</span>
                                </div>
                            </div>
                        </el-form-item>
                    </el-col>
                </el-row>
            </el-form>
            <template #footer>
                <span class="dialog-footer">
                    <el-button @click="onCancel" size="default">取消</el-button>
                    <el-button type="primary" @click="submitValidate(serverDialogFormRef)" size="default">{{
                        state.dialog.submitTxt }}</el-button>
                </span>
            </template>
        </el-dialog>
        <el-dialog v-model="candidateDialog.show" title="选择要填入的服务" width="820px" append-to-body draggable>
            <div class="candidate-tip">
                识别到 {{ candidateDialog.total }} 个服务{{ candidateDialog.stopped ? "（已手动停止，仅含已识别结果）" : "" }}，候选
                {{ candidateDialog.rows.length }} 个（当前显示 {{ filteredCandidates.length }} 个）；服务路径组最高容量
                10 组，还可填 {{ candidateDialog.limit }} 组：已选 {{ candidateCheckedCount }}
                组。确认后按勾选结果填入；直接关闭不修改现有服务组。
            </div>
            <div class="candidate-toolbar">
                <el-input v-model="candidateSearch" class="candidate-search" clearable
                    placeholder="搜索服务标识 / 服务类型 / 发布路径，空格分隔多个关键词" />
                <el-button class="candidate-clear" :disabled="candidateCheckedCount === 0"
                    @click="onClearCandidates">清除已选</el-button>
            </div>
            <el-table :data="filteredCandidates" height="360" size="small" border>
                <el-table-column width="50" align="center">
                    <template #default="{ row }">
                        <el-checkbox :model-value="row.checked"
                            :disabled="!row.checked && candidateCheckedCount >= candidateDialog.limit"
                            @change="onToggleCandidate(row, $event)" />
                    </template>
                </el-table-column>
                <el-table-column prop="serviceType" label="服务类型" width="130" />
                <el-table-column prop="identity" label="服务标识" min-width="230" show-overflow-tooltip />
                <el-table-column prop="path" label="发布路径" min-width="300" show-overflow-tooltip />
            </el-table>
            <template #footer>
                <span class="dialog-footer">
                    <el-button @click="candidateDialog.show = false" size="default">关闭</el-button>
                    <el-button type="primary" @click="onConfirmCandidates" size="default">按勾选回填</el-button>
                </span>
            </template>
        </el-dialog>
    </div>
</template>

<script setup lang="ts" name="serverDialog">
import { computed, nextTick, reactive, ref } from "vue";
import type { FormInstance, FormRules } from "element-plus";
import { ElMessage } from "element-plus";
import _ from "lodash";
import { useServerDb } from "@/database/servers/index";
import { useProjectDb } from "@/database/project/index";
import { useFolderDetectRuleDb } from "@/database/folderDetectRule/index";
import { useServiceDiscovery } from "@/composables/useServiceDiscovery";
import { cmdInvoke } from "@/utils/command";
import { buildRemoteDirExistsCommand, joinRemotePath } from "@/utils/remoteFs";
import { getDefaultSubObject } from "@/utils/other";
import { verifiyNumberInteger } from "@/utils/toolsValidate";
import { CirclePlus, Remove } from "@element-plus/icons-vue";

// 定义子组件向父组件传值/事件
const emit = defineEmits(["refresh"]);

// 引入服务器管理数据库
const serverDb = useServerDb();
const projectDb = useProjectDb();

// 定义变量内容
const serverDialogFormRef = ref();
const projectList = ref<RowProjectType[]>();

const state = reactive<FormDialogType<RowServerType>>({
    ruleForm: {
        id: null,
        projectId: null,
        projectName: null,
        name: "",
        os: 1,
        ip: "",
        port: 22,
        account: "",
        pwd: "",
        description: null,
        serviceBackupPath: null,
        assemblyStagingPath: null,
        defaultServerPaths: [],
        uploadPaths: [],
    },
    dialog: {
        show: false,
        type: "add",
        editId: null,
        title: "提示",
        submitTxt: "确定",
    },
});

// 默认服务路径组（保证为数组，供模板渲染与增删操作使用）
const defaultServerPaths = computed<ServerDefaultPathType[]>(() => {
    if (!Array.isArray(state.ruleForm.defaultServerPaths)) {
        state.ruleForm.defaultServerPaths = [];
    }
    return state.ruleForm.defaultServerPaths;
});

// 服务类型选项（与应用配置各服务页签对应）
const serviceTypeOptions = ["WebApiHost", "ScheduleServer", "WebClient", "WpfClient", "SpcMonitor"];

// 文件管理路径（保证为数组，供模板渲染与增删操作使用）
const UPLOAD_PATH_LIMIT = 10;
const uploadPaths = computed<string[]>(() => {
    if (!Array.isArray(state.ruleForm.uploadPaths)) {
        state.ruleForm.uploadPaths = [];
    }
    return state.ruleForm.uploadPaths;
});
const addUploadPath = () => {
    if (uploadPaths.value.length >= UPLOAD_PATH_LIMIT) return;
    uploadPaths.value.push("");
};
const removeUploadPath = (index: number) => {
    uploadPaths.value.splice(index, 1);
};
const updateUploadPath = (index: number, value: string) => {
    uploadPaths.value[index] = value;
};

// 服务发现（复用服务发现能力，仅追加不覆盖已有组）
const { loadPrefixes, scanRemote, error: discoveryError, progress: discoveryProgress, stopped: discoveryStopped } = useServiceDiscovery();
const discovering = ref(false);
const stoppingDiscovery = ref(false);

// 停止识别服务：置位后端独立取消标记，当前前缀查询会立即结束并返回已识别结果
const onStopDiscoverServices = async () => {
    if (!discovering.value || stoppingDiscovery.value) return;
    stoppingDiscovery.value = true;
    await cmdInvoke("cancel_service_discovery", { cancel: true });
};

// 按服务名/显示名推断服务类型（先专后泛，避免 WpfClient 被 WebClient 命中）
const inferServiceType = (serviceName: string, displayName: string) => {
    const text = `${serviceName} ${displayName}`.toLowerCase();
    if (text.includes("wpfclient")) return "WpfClient";
    if (text.includes("webapihost")) return "WebApiHost";
    if (text.includes("scheduleserver")) return "ScheduleServer";
    if (text.includes("spcmonitor")) return "SpcMonitor";
    if (text.includes("webclient")) return "WebClient";
    return null;
};

// 服务路径组上限
const SERVER_PATH_GROUP_LIMIT = 10;

// 候选弹窗：识别结果统一在此勾选后回填，不再自动填入
type DiscoverCandidateRow = {
    key: string;
    serviceType: string | null;
    identity: string;
    path: string;
    checked: boolean;
};
const candidateDialog = reactive({
    show: false,
    stopped: false,
    total: 0,
    // 剩余可填名额（最高 10 组 - 现有组数）
    limit: 0,
    rows: [] as DiscoverCandidateRow[],
});
const candidateCheckedCount = computed(() => candidateDialog.rows.filter((row) => row.checked).length);
// 候选框搜索：按空格拆词，逐词在「服务类型 + 服务标识 + 发布路径」中模糊匹配（忽略大小写）
const candidateSearch = ref("");
const filteredCandidates = computed(() => {
    const keywords = candidateSearch.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
    if (keywords.length === 0) return candidateDialog.rows;
    return candidateDialog.rows.filter((row) => {
        const text = `${row.serviceType ?? ""} ${row.identity} ${row.path}`.toLowerCase();
        return keywords.every((keyword) => text.includes(keyword));
    });
});
const onToggleCandidate = (row: DiscoverCandidateRow, checked: any) => {
    if (!!checked && candidateCheckedCount.value >= candidateDialog.limit) {
        ElMessage.warning(
            `最多还可填入 ${candidateDialog.limit} 组（最高容量 ${SERVER_PATH_GROUP_LIMIT} 组），请先取消其它勾选`
        );
        return;
    }
    row.checked = !!checked;
};
// 清除已选：全部候选（含被搜索过滤掉的）取消勾选
const onClearCandidates = () => {
    for (const row of candidateDialog.rows) row.checked = false;
};

// 识别服务：扫描远端服务，识别结果统一弹窗勾选后填入（原有组不动，重复的跳过）
const onDiscoverServices = async () => {
    if (discovering.value) return;
    // 已满 10 组时禁止识别（按钮同时置灰），明确告知容量上限
    if (defaultServerPaths.value.length >= SERVER_PATH_GROUP_LIMIT) {
        ElMessage.warning(
            `服务路径组最高容量为 ${SERVER_PATH_GROUP_LIMIT} 组，已达上限，请先删除部分组后再识别`
        );
        return;
    }
    if (!state.ruleForm.ip || !state.ruleForm.account || !state.ruleForm.pwd) {
        ElMessage.warning("请先填写 IP、账号、密码，再进行服务识别！");
        return;
    }
    discovering.value = true;
    stoppingDiscovery.value = false;
    try {
        await loadPrefixes();
        const items = await scanRemote({
            ip: String(state.ruleForm.ip),
            port: Number(state.ruleForm.port) || 22,
            account: String(state.ruleForm.account),
            pwd: String(state.ruleForm.pwd),
            os: Number(state.ruleForm.os),
        });
        const stopped = discoveryStopped.value;
        if (discoveryError.value) {
            ElMessage.error(`服务识别失败：${discoveryError.value}`);
            return;
        }
        if (!items || items.length < 1) {
            ElMessage.info(
                stopped
                    ? "已手动停止，未识别到匹配前缀的服务"
                    : "未识别到匹配前缀的服务，可在服务发现设置中调整服务名前缀后重试"
            );
            return;
        }
        const capacity = Math.max(0, SERVER_PATH_GROUP_LIMIT - defaultServerPaths.value.length);
        // 候选 = 排除已配置组与本次识别内部重复项后的全部服务（保留扫描顺序，默认全部不勾选）
        const existingKeys = new Set(
            defaultServerPaths.value
                .map((group) => (group.identity ?? "").trim().toLowerCase())
                .filter((key) => key !== "")
        );
        const seenKeys = new Set<string>();
        const candidates: DiscoverCandidateRow[] = [];
        for (const item of items) {
            const identity = (item.serviceName ?? "").trim();
            if (!identity) continue;
            const key = identity.toLowerCase();
            if (existingKeys.has(key) || seenKeys.has(key)) continue;
            seenKeys.add(key);
            candidates.push({
                key,
                serviceType: inferServiceType(item.serviceName ?? "", item.displayName ?? ""),
                identity,
                path: item.suggestedPublishPath ?? "",
                checked: false,
            });
        }
        if (candidates.length === 0) {
            ElMessage.info(`识别到 ${items.length} 个服务，均已在服务路径组中，无需追加`);
            return;
        }
        // 统一弹窗勾选，不自动填入任何服务
        candidateDialog.stopped = stopped;
        candidateDialog.total = items.length;
        candidateDialog.limit = capacity;
        candidateDialog.rows = candidates;
        candidateSearch.value = "";
        candidateDialog.show = true;
    } catch (e: any) {
        ElMessage.error("服务识别出错：" + (e?.message ?? String(e)));
    } finally {
        discovering.value = false;
        stoppingDiscovery.value = false;
    }
};

// 候选框确认：按勾选结果填入（原有组与扫描前已填内容不变）
const onConfirmCandidates = () => {
    const picked = candidateDialog.rows.filter((row) => row.checked);
    if (picked.length === 0) {
        candidateDialog.show = false;
        candidateSearch.value = "";
        ElMessage.info("未勾选任何服务，未修改服务路径组");
        return;
    }
    for (const row of picked) {
        defaultServerPaths.value.push({
            serviceType: row.serviceType,
            identity: row.identity,
            path: row.path,
        });
    }
    candidateDialog.show = false;
    candidateSearch.value = "";
    ElMessage.success(`已按勾选填入 ${picked.length} 组服务路径，请确认后保存`);
};

// 文件管理路径比较键（去空白、去尾部斜杠、忽略大小写，用于去重）
const uploadPathKey = (path: string) =>
    String(path ?? "").trim().replace(/[\\/]+$/, "").toLowerCase();

// 识别文件夹：按设置页配置的识别子路径，在各服务发布路径下探测，存在则加入文件管理路径
// 提示口径与「识别服务」一致：识别不到的目录静默跳过，不做明细提示
const detectingFolders = ref(false);

/** 远端目录存在性探测（必定 exit 0 的命令，输出 1/0） */
const probeRemoteDir = async (path: string): Promise<"exists" | "missing" | "failed"> => {
    const result = await cmdInvoke<string>("execute_remote_command", {
        username: state.ruleForm.account,
        password: state.ruleForm.pwd,
        server: `${state.ruleForm.ip}:${state.ruleForm.port}`,
        command: buildRemoteDirExistsCommand(Number(state.ruleForm.os), path),
        // 探测类命令无需重试，避免 3 次等待与重试日志
        retryCount: 1,
    });
    if (result.code !== 0) return "failed";
    return String(result.data ?? "").trim() === "1" ? "exists" : "missing";
};

const onDetectFolders = async () => {
    if (detectingFolders.value) return;
    if (!state.ruleForm.ip || !state.ruleForm.account || !state.ruleForm.pwd) {
        ElMessage.warning("请先填写 IP、账号、密码，再进行文件夹识别！");
        return;
    }
    // 服务路径组（过滤掉未填发布路径的）
    const groups = (state.ruleForm.defaultServerPaths || []).filter((group) => (group.path ?? "").trim() !== "");
    if (groups.length === 0) {
        ElMessage.warning("未配置服务路径，请先点击「识别服务」或手动填写发布路径！");
        return;
    }
    // 识别子路径来自设置页配置（与「服务发现前缀」同模式）
    const folderDetectRuleDb = useFolderDetectRuleDb();
    await folderDetectRuleDb.seedDefaults();
    const ruleResult = await folderDetectRuleDb.getRules();
    if (ruleResult.code !== 0) {
        ElMessage.error(ruleResult.msg);
        return;
    }
    const subPaths = (ruleResult.data || [])
        .filter((rule) => rule.enabled === 1)
        .map((rule) => String(rule.subPath ?? "").trim())
        .filter(Boolean);
    if (subPaths.length === 0) {
        ElMessage.info("未配置识别路径，可在设置页的「文件夹识别路径」中配置后重试");
        return;
    }

    // 候选目录 = 每个服务发布路径 × 每个识别子路径（基路径去重，避免重复探测）
    const uniqueByPathKey = (paths: string[]) => {
        const keys = new Set<string>();
        return paths.filter((path) => {
            const key = uploadPathKey(path);
            if (!key || keys.has(key)) return false;
            keys.add(key);
            return true;
        });
    };
    const baseList = uniqueByPathKey(groups.map((group) => String(group.path).trim()));
    const candidates = uniqueByPathKey(
        baseList.flatMap((base) => subPaths.map((subPath) => joinRemotePath(base, subPath)))
    );

    detectingFolders.value = true;
    const found: string[] = [];
    try {
        for (const candidate of candidates) {
            // 识别不到（missing）或探测失败（failed）一律静默跳过，与「识别服务」处理模式一致
            const dirState = await probeRemoteDir(candidate);
            if (dirState === "exists") found.push(candidate);
        }

        // 清掉空输入行后追加（去重、上限 10）
        state.ruleForm.uploadPaths = uploadPaths.value.filter((path) => path.trim() !== "");
        const existingKeys = new Set(state.ruleForm.uploadPaths.map(uploadPathKey).filter(Boolean));
        let added = 0;
        for (const detectedPath of found) {
            if (state.ruleForm.uploadPaths.length >= UPLOAD_PATH_LIMIT) break;
            const key = uploadPathKey(detectedPath);
            if (!key || existingKeys.has(key)) continue;
            existingKeys.add(key);
            state.ruleForm.uploadPaths.push(detectedPath);
            added++;
        }

        if (found.length > 0) {
            ElMessage.success(`识别到 ${found.length} 个文件夹：新增 ${added} 个，请确认后保存`);
        } else {
            ElMessage.info("未识别到匹配的文件夹，可在设置中调整文件夹识别路径后重试");
        }
    } catch (e: any) {
        ElMessage.error("识别文件夹出错：" + (e?.message ?? String(e)));
    } finally {
        detectingFolders.value = false;
    }
};

// 表单验证规则
const formRules = reactive<FormRules>({
    projectId: [{ required: true, message: "请选择所属项目（可选「全部项目」）！", trigger: "change" }],
    name: [{ required: true, message: "请选择服务器名称！", trigger: "blur" }],
    os: [{ required: true, message: "请选择系统！", trigger: "blur" }],
    ip: [{ required: true, message: "请输入IP地址！", trigger: "blur" }],
    port: [{ required: true, message: "请输入端口！", trigger: "blur" }],
    account: [{ required: true, message: "请输入登录账号！", trigger: "blur" }],
    pwd: [{ required: true, message: "请输入登录密码！", trigger: "blur" }],
});

// 提交验证
const submitValidate = async (formEl: FormInstance | undefined) => {
    if (!formEl) return;
    await formEl.validate((valid, fields) => {
        if (valid) {
            onSubmit();
        } else {
            console.warn("未验证通过!", fields);
        }
    });
};

// 打开弹窗
const openDialog = async (type: string, row: RowServerType) => {
    /* Start: 重置表单内容 */
    state.ruleForm = getDefaultSubObject(state.ruleForm);
    // projectId 0 = 全部项目（所有项目可用），新增时默认；null 视为全部项目
    if (state.ruleForm.projectId == null) state.ruleForm.projectId = 0;
    if (state.ruleForm.os == 0) state.ruleForm.os = 1;
    if (state.ruleForm.port == 0) state.ruleForm.port = 22;
    if (!Array.isArray(state.ruleForm.defaultServerPaths)) state.ruleForm.defaultServerPaths = [];
    if (!Array.isArray(state.ruleForm.uploadPaths)) state.ruleForm.uploadPaths = [];
    state.dialog.editId = null;
    state.dialog.type = "add";
    candidateDialog.show = false;
    candidateDialog.stopped = false;
    candidateDialog.rows = [];
    candidateSearch.value = "";
    /* End: 重置表单内容 */
    await getProjectList();
    nextTick(() => {
        if (type === "edit") {
            state.dialog.type = "edit";
            state.dialog.editId = row.id;
            Object.assign(state.ruleForm, row);
            // 存量数据 project_id 为 null 的服务器按「全部项目」回显
            if (state.ruleForm.projectId == null) state.ruleForm.projectId = 0;
            if (!Array.isArray(state.ruleForm.defaultServerPaths)) state.ruleForm.defaultServerPaths = [];
            // 数组深拷贝一份，避免弹窗内增删直接改到列表行数据
            state.ruleForm.uploadPaths = Array.isArray(row.uploadPaths) ? [...row.uploadPaths] : [];
            state.dialog.title = "修改服务器";
            state.dialog.submitTxt = "修改";
        } else {
            state.dialog.title = "新增服务器";
            state.dialog.submitTxt = "新增";
        }
        state.dialog.show = true;
    });
};

// 关闭弹窗
const closeDialog = () => {
    state.dialog.show = false;
};

// 取消
const onCancel = () => {
    closeDialog();
};

// 提交
const onSubmit = async () => {
    // 过滤掉服务标识与发布路径均为空的组
    state.ruleForm.defaultServerPaths = (state.ruleForm.defaultServerPaths || []).filter(
        (item) => (item.identity ?? "") !== "" || (item.path ?? "") !== ""
    );
    // 文件管理路径：去空、去重（忽略大小写），保持录入顺序
    const uploadPathKeys = new Set<string>();
    state.ruleForm.uploadPaths = (state.ruleForm.uploadPaths || []).filter((path) => {
        const key = uploadPathKey(path);
        if (!key || uploadPathKeys.has(key)) return false;
        uploadPathKeys.add(key);
        return true;
    }).map((path) => path.trim());
    // projectId 0 = 全部项目，落库为 null（查询时按 project_id is null 带出）
    if (state.ruleForm.projectId === 0) state.ruleForm.projectId = null;
    if (state.dialog.type == "edit") {
        // 修改
        let updateResult = await serverDb.updateServer(state.ruleForm);
        if (updateResult.code === 0) {
            ElMessage.success("修改成功！");
            closeDialog(); // 关闭弹窗
            emit("refresh");
        } else {
            ElMessage.error(updateResult.msg);
        }
        return;
    }

    // 添加
    let insertResult = await serverDb.insertServer(state.ruleForm);
    if (insertResult.code === 0) {
        ElMessage.success("添加成功！");
        closeDialog(); // 关闭弹窗
        emit("refresh");
    } else {
        ElMessage.error(insertResult.msg);
    }
};

// 新增默认服务路径组
const addDefaultServerPath = () => {
    defaultServerPaths.value.push({ serviceType: null, identity: "", path: "" });
};

// 移除默认服务路径组
const removeDefaultServerPath = (index: number) => {
    defaultServerPaths.value.splice(index, 1);
};

// 查询项目信息
const getProjectList = async () => {
    let dataResult = await projectDb.getProjectList({
        code: null,
        name: null,
        sorting: "id DESC",
        skipCount: 0,
        maxResultCount: 1000,
    });
    if (dataResult.code !== 0) {
        ElMessage.error(dataResult.msg);
        return;
    }
    projectList.value = dataResult.data.data;
};

// 暴露变量
defineExpose({
    openDialog,
});
</script>
<style lang="scss" scoped>
.default-server-paths {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
}

.default-server-paths-actions {
    display: flex;
    align-items: center;
    gap: 10px;
}

.upload-path-tip {
    font-size: 12px;
    color: var(--el-text-color-secondary);
}

.candidate-tip {
    margin-bottom: 10px;
    font-size: 13px;
    line-height: 1.6;
    color: var(--el-text-color-secondary);
}

.candidate-toolbar {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 10px;
}

.candidate-search {
    flex: 1;
}

.default-server-path-item {
    position: relative;
    width: 100%;
    border: 1px solid #dcdfe6;
    border-radius: 4px;
    padding: 8px 30px 8px 8px;

    .el-input+.el-input {
        margin-top: 5px;
    }

    .path-type-select {
        width: 100%;
        margin-bottom: 5px;
    }

    .path-remove {
        position: absolute;
        top: 7px;
        right: 7px;
        cursor: pointer;
    }
}
</style>
<style lang="scss">
.el-overlay .el-overlay-dialog .el-dialog .el-dialog__body {
    padding: 0px !important;
}
</style>
