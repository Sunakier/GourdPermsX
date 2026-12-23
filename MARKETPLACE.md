# GourdPermsX 与 Pumpkin Market

本文记录把 GourdPermsX 发布到 Pumpkin Market 的准备情况和操作顺序。

当前本地独立分支是 `codex/gourdpermsx`。Git `origin` 仍指向原作者仓库，推送前应添加并切换到你自己的 fork remote。

## 原项目条目参考

查询市场 REST API 时，现有条目如下。

| 字段 | 值 |
| --- | --- |
| 名称 | `GourdPerms` |
| 版本 | `1.4.1` |
| 市场记录的 API 版本 | `0.1.0` |
| 分类 | `Admin Tools` |
| 类型 | 免费 |
| 开发者 | `stormyyy` |
| 数字 ID | `18` |
| 公共 ID | `9WfbQ2h0` |
| 页面 | [GourdPerms on Pumpkin Market](https://market.pumpkinmc.org/plugin/9WfbQ2h0-gourdperms) |

这个条目属于原作者 `stormyyy`。GourdPermsX 是独立维护的分支，不应编辑、上传或复用这个条目。它只用于确认原项目的版本、分类和市场审核要求。GourdPermsX 需要在自己的开发者账号下创建全新的市场草稿，并获得新的公共 ID。

## 改名带来的变化

这个版本把插件元数据名称改为 `GourdPermsX`，Cargo 版本提升到 `1.5.0`，构建文件名变为 `GourdPermsX.wasm`。

Pumpkin 会根据元数据名称选择数据目录，因此运行升级时需要注意下面几点。

1. 关闭服务器并移除旧的 `plugins/GourdPerms.wasm`。不要让旧插件和新插件同时加载。
2. 在服务器主机上备份并复制 `plugins/data/GourdPerms/` 到 `plugins/data/GourdPermsX/`，然后放入 `plugins/GourdPermsX.wasm`。WASM 沙箱只预打开当前插件的数据目录，旧目录复制需要由服主在启动前完成。
3. 如果新目录已经有文件，请在启动前自行备份并决定要保留的目录。插件不会覆盖或合并两个目录。
4. 把 `pumpkin.toml` 中以 `GourdPerms` 为键的插件覆盖配置改成 `GourdPermsX`。
5. 把其他插件的 IPC 目标和新配置中的权限节点从 `GourdPerms` 更新为 `GourdPermsX`。新的节点前缀是 `GourdPermsX:`。命令检查和聊天格式化在迁移期间仍接受旧权限节点，但新配置应使用新前缀。

旧版数据库迁移仍然保留 `GourdPerms::data::*` 的序列化类型名。这些字符串是历史数据库格式的一部分，不能随着显示名称一起替换。

## 推荐的首次发布流程

### 1. 准备市场账号

在 [Pumpkin Market](https://market.pumpkinmc.org/) 登录开发者账号。先完成账号邮箱验证和双因素认证。市场前端在保存条目和发布版本时可能要求双因素认证。

### 2. 创建新的 Store Listing 草稿

在开发者面板选择添加插件，创建一个新的草稿。不要打开原作者的 `GourdPerms` 条目进行修改。

- 名称改为 `GourdPermsX`
- 分类保留 `Admin Tools`
- 英文描述说明权限组、继承、通配符、上下文、临时节点、离线用户、主组、晋升轨道和 IPC
- 中文描述与英文功能保持一致
- Source Link 指向你自己的 GourdPermsX 仓库。当前本地 `origin` 仍然指向原作者仓库，推送前需要换成你的 fork remote
- 关键词使用 `permissions, ranks, groups, inheritance, wildcard, PumpkinMC`
- 上传清晰的图标和至少一张功能截图
- 录入 `/gp` 和 `/GourdPermsX` 命令及其权限节点
- 说明插件只使用 `fs.read.data` 和 `fs.write.data`，没有网络遥测，也不会访问数据目录之外的文件

市场的 [Review Guidelines](https://market.pumpkinmc.org/guidelines) 要求插件完整可用，链接、图标和元数据准确，代码不能包含后门或远程执行逻辑。若插件向外部服务器发送数据，描述中还必须说明用途并提供关闭选项。GourdPermsX 当前没有这类外部通信。

### 3. 构建并自测 WASM

在本目录运行下面的命令。

```bash
cargo check --locked
cargo build --locked --release
```

`.cargo/config.toml` 已把目标设置为 `wasm32-wasip3`，构建产物位于 `target/wasm32-wasip3/release/GourdPermsX.wasm`。上传前建议记录校验值。

现有市场记录显示 API `0.1.0`，而源码依赖 `pumpkin-plugin-api = 0.3.0`。上传页面应以新 WASM 检测到的 API 版本为准。如果市场拒绝该版本，先确认目标 Pumpkin 版本和插件 API 的兼容关系，再决定是否需要单独构建旧 API 分支。

```bash
sha256sum target/wasm32-wasip3/release/GourdPermsX.wasm
```

在 Windows PowerShell 中可以使用下面的命令。

```powershell
(Get-FileHash .\target\wasm32-wasip3\release\GourdPermsX.wasm -Algorithm SHA256).Hash
```

至少完成一次全新的 Pumpkin 启动和一次手动复制旧数据后的升级启动。确认插件元数据显示为 `GourdPermsX 1.5.0`，命令可用，旧数据库和语言文件可以读取。

### 4. 发布版本

在新草稿的版本上传页面选择 `GourdPermsX.wasm`，版本填写 `1.5.0`，发布轨道选择 `stable`，并填写简短的发布说明。市场会检查 WASM 格式、Pumpkin API 版本和插件元数据。通过发布准备检查后提交审核。

当前仓库使用原作者的 Codeberg remote，没有现成的 GitHub 市场发布 workflow。首次创建条目适合先通过 Market Studio 手动上传。之后如果需要自动发布，可以使用带有 `plugins:update` 和 `plugins:versions:upload` 权限的市场 API key，并把它放在 CI 的 secret 中。不要把 key 写进仓库或聊天消息。

社区发布工具记录的自动上传接口是 `PUT /api/plugins/{numeric-id}`，使用 Bearer token 和 multipart 的 `wasm`、`metadata` 字段。这个接口只更新已有条目，不负责创建新条目。创建草稿和首次审核应通过市场开发者面板完成。参考 [Pumpkin Market API notes](https://filiphsps.github.io/pumpkin-plugins/guides/pumpkin-market-api) 和 [CI and releases guide](https://filiphsps.github.io/pumpkin-plugins/guides/ci-and-releases)。

### 5. 发布后的安装验证

公开后使用新条目的公共 ID 安装。`ppm` 会把市场插件记录到 `plugins/.ppm.lock`，便于在新服务器上恢复相同版本。

```bash
ppm install https://market.pumpkinmc.org/plugin/<new-public-id>
```

也可以直接使用新公共 ID。

```bash
ppm install <new-public-id>
```

## 发布前检查表

- [ ] 已在自己的市场账号下创建新的 `GourdPermsX` 条目
- [ ] 新条目没有修改原作者的 `GourdPerms` listing
- [ ] 条目版本填写 `1.5.0`
- [ ] 图标、截图、Source Link 和中英文描述已更新
- [ ] 命令和权限元数据使用 `GourdPermsX`
- [ ] `GourdPermsX.wasm` 通过市场的 WASM 检查
- [ ] 全新服务器启动通过
- [ ] 旧数据目录迁移启动通过
- [ ] 关闭旧的 `GourdPerms.wasm`，没有双插件加载
- [ ] 审核说明中披露了文件权限和无网络通信
- [ ] 发布后用新公共 ID 安装并检查 `plugins/.ppm.lock`

## 参考资料

- [Pumpkin 插件开发介绍](https://docs.pumpkinmc.org/zh_cn/plugin-dev/introduction)
- [Pumpkin Rust 基本逻辑](https://docs.pumpkinmc.org/zh_cn/plugin-dev/rust/basic-logic)
- [Pumpkin 插件运行配置](https://docs.pumpkinmc.org/config/plugins)
- [Pumpkin Market Review Guidelines](https://market.pumpkinmc.org/guidelines)
- [Pumpkin Package Manager](https://github.com/Pumpkin-MC/ppm)
