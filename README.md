# 🛡️ Wasm-Safe-Agent

> **“把 AI 的大脑关进 Wasm 的笼子里，但给它留一份永不磨灭的记忆。”**

本项目是一个基于 **WebAssembly (Wasmtime)** 开发的安全 Agent 运行沙盒。它展示了如何通过物理隔离的环境，让 AI 在无法窥探宿主隐私的前提下，实现长期的、自主的状态管理。

---

### 🌟 核心特性

- **🔒 零信任架构**: 利用 Wasm 的隔离性，Agent 只有通过特定的 WIT 接口才能与外界通讯。
- **💾 自主状态机**: 采用自定义 `[SAVE/DELETE]` 协议，AI 可以主动决定哪些信息需要存入磁盘（如：学习计划、用户身份）。
- **⏳ 资源审计 (Fuel)**: 基于 Wasmtime 的燃料机制，精准限制 Agent 的计算资源，防止逻辑死循环。
- **⚛️ 物理研究员友好**: 专为需要处理敏感学术数据、又想利用 AI 自动化的科研场景设计。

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

### 🔌 进阶：如何扩展 Agent 能力？ (Extension Guide)

本项目基于 WebAssembly 组件模型，增加功能遵循 **“契约优先”** 的原则。以下是以增加一个“物理计算工具”为例的开发流程：

#### 1. 定义契约 (`wit/`)
在 `agent-world.wit` 中增加一个新的接口，定义插件可见的函数。
```wit
interface physics-lab {
    // 计算洛伦兹因子
    calculate-lorentz: func(velocity: f64) -> f64;
}

world agent-world {
    import physics-lab; 
}
```

#### 2. 宿主实现 (`host/src/main.rs`)
在 Rust 宿主程序中实现该逻辑。
```rust
#[async_trait]
impl local::provider::physics_lab::Host for MyState {
    async fn calculate_lorentz(&mut self, v: f64) -> wasmtime::Result<f64> {
        let c = 299792458.0;
        Ok(1.0 / (1.0 - (v * v) / (c * c)).sqrt())
    }
}
```

#### 3. 插件调用 (`plugin/src/lib.rs`)
在插件逻辑中调用该函数，并告诉 AI 它现在拥有了这个工具。
```rust
let gamma = physics_lab::calculate_lorentz(200000000.0);
```

---

### 🔌 多模型支持 (Multi-Model Support)

由于采用了 **OpenAI 兼容协议**，你可以无缝切换不同的模型后端。这确保了 Agent 的**主权**：记忆在本地，大脑在云端，随时可以搬家。

---

### 🗺️ 未来路线图 (Roadmap)
- [ ] **Physics Toolset**: 集成常用的物理常量查询与高精度公式计算。
- [ ] **LaTeX Support**: 优化 Agent 对物理公式的渲染输出。
- [ ] **Local LLM**: 支持在本地沙盒内调度轻量级模型。

### 🗺️ 未来路线图 (Roadmap)
- [ ] **Physics Toolset**: 集成常用的物理常量查询与高精度公式计算。
- [ ] **LaTeX Support**: 优化 Agent 对物理公式的渲染输出。
- [ ] **Local LLM**: 支持在本地沙盒内调度轻量级模型。
