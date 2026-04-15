# 🛡️ Wasm-Safe-Agent

> **“把 AI 的大脑关进 Wasm 的笼子里，但给它留一份永不磨灭的记忆。”**

本项目是一个基于 **WebAssembly (Wasmtime)** 开发的安全 Agent 运行沙盒。它展示了如何通过物理隔离的环境，让 AI 在无法窥探宿主隐私的前提下，实现长期的、自主的状态管理。

---

### 🌟 核心特性

- **🔒 零信任架构**: 利用 Wasm 的隔离性，Agent 只有通过特定的 WIT 接口才能与外界通讯。
- **💾 自主状态机**: 采用自定义 `[SAVE/DELETE]` 协议，AI 可以主动决定哪些信息需要存入磁盘（如：学习计划、用户身份）。
- **⏳ 资源审计 (Fuel)**: 基于 Wasmtime 的燃料机制，精准限制 Agent 的计算资源，防止逻辑死循环。

---

### 🏗️ 快速运行 (Quick Start)

#### 1. 编译插件 (Plugin)
进入插件目录，编译为 Wasm 目标文件：
```bash
cd plugin
cargo build --target wasm32-unknown-unknown --release
```

#### 2. 配置环境变量
在运行前，请根据你的 API 来源配置以下信息（推荐写入 `.env` 文件）：

```bash
# 以硅基流动 (SiliconFlow) 为例
export AI_API_KEY="你的sk-key"
export AI_BASE_URL="[https://api.siliconflow.cn/v1](https://api.siliconflow.cn/v1)"
export AI_MODEL_NAME="deepseek-ai/DeepSeek-V3"
```

#### 3. 运行宿主程序 (Host)
```bash
cd ../host
cargo run
```

---

### 🔌 多模型支持 (Multi-Model Support)

由于采用了 **OpenAI 兼容协议**，你可以无缝切换不同的模型后端。这确保了 Agent 的**主权**：记忆在本地，大脑在云端，随时可以搬家。

---

### 🛠️ 开发者指南：如何扩展功能？

如果你想为 Agent 增加新的工具（比如物理计算、搜索等），只需遵循 **WIT 模式**：

1. **定义接口 (`wit/`)**: 在 `.wit` 文件中声明函数签名。
2. **宿主实现 (`host/`)**: 在 Rust 宿主程序中实现该逻辑。
3. **插件调用 (`plugin/`)**: 让 AI 逻辑在沙盒内安全地调用该函数。

---

### 🗺️ 未来路线图 (Roadmap)
- [ ] **Physics Toolset**: 集成常用的物理常量查询与高精度公式计算。
- [ ] **LaTeX Support**: 优化 Agent 对物理公式的渲染输出。
- [ ] **Local LLM**: 支持在本地沙盒内调度轻量级模型。
