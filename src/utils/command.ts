import { invoke } from "@tauri-apps/api/core";
import type { InvokeArgs } from "@tauri-apps/api/core";

const REMOTE_STDIN_THRESHOLD = 200;
const POWERSHELL_STDIN_COMMAND = "powershell -NoProfile -NonInteractive -Command -";
const POWERSHELL_ENCODED_PREFIX = "powershell -NoProfile -EncodedCommand ";

/**
 * 调用Rust后台命令
 * @param cmd 命令(函数)名称
 * @param args 参数
 */
export function cmdInvoke<T = any>(cmd: string, args?: InvokeArgs): Promise<DataResultType<T>> {
    let invokeArgs = args;
    if (
        cmd === "execute_remote_command" &&
        args &&
        !(args instanceof ArrayBuffer) &&
        !Array.isArray(args)
    ) {
        const namedArgs = args as Record<string, unknown>;
        if (typeof namedArgs.command === "string") {
            const command = namedArgs.command;
            // 远端 SSH exec 通道对命令行约 240 字符截断，长命令改由 stdin 下发；
            // Windows 编码命令交给 powershell -Command - 在内存解码执行（不依赖 /bin/sh、不嵌套子进程），
            // 其余长命令仍走 /bin/sh -s
            if (command.length > REMOTE_STDIN_THRESHOLD) {
                if (command.startsWith(POWERSHELL_ENCODED_PREFIX)) {
                    const encoded = command.slice(POWERSHELL_ENCODED_PREFIX.length).trim();
                    invokeArgs = {
                        ...namedArgs,
                        command: POWERSHELL_STDIN_COMMAND,
                        stdinScript: `$__psEncodedScript = [Text.Encoding]::Unicode.GetString([Convert]::FromBase64String('${encoded}')); Invoke-Expression $__psEncodedScript\n`,
                    };
                } else {
                    invokeArgs = { ...namedArgs, command: "/bin/sh -s", stdinScript: `${command}\n` };
                }
            }
        }
    }
    return new Promise(resolve => {
      invoke(cmd, invokeArgs)
        .then((result: any) => {
          resolve({
            code: 0,
            msg: `调用[${cmd}]成功！`,
            data: result
          });
        })
        .catch((err: any) => {
          const errMsg = `调用[${cmd}]失败！`;
          resolve({
            code: -1,
            msg: errMsg,
            data: err
          });
          console.error(errMsg, err);
        });
        // reject(err);
    });
}

/**
 * 将 Windows 远程命令兼容处理
 * @param command 原始命令（可能含 cmd 内置语法：if / mkdir / cd /d / && 等）
 */
export const wrapWinCmd = (command: string): string => {
  return command;
};