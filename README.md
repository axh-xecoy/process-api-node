# process-api-node

Node.js 原生扩展（napi-rs），提供进程/内存/窗口相关能力（Windows）。

## 本地构建

```bash
pnpm install
pnpm build
```

运行 `pnpm build` 后，你会在项目根目录看到 `process-api-node.[platform].node` 文件（例如 Windows 下的 `process-api-node.win32-x64-msvc.node`）。

## 测试

```bash
pnpm test
```

## 导入 / 使用示例

### 作为包使用

```js
import { openProcess } from 'process-api-node'

const handle = openProcess(process.pid)
console.log(handle.pid, handle.pointerWidth)
```

### monorepo / 本地调试使用路径导入

```js
import { openProcess } from '../process-api-node/index.js'

const handle = openProcess(process.pid)
console.log(handle.pid, handle.pointerWidth)
```
