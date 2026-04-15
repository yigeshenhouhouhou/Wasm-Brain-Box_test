use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use wasmtime::component::{Component, Linker, ResourceTable};
use wasmtime::{Config, Engine, Store};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiView};
use async_trait::async_trait;

wasmtime::component::bindgen!({
    path: "../wit",
    world: "agent-world",
    async: true, 
});

// --- 持久化逻辑：将记忆存入 memory.json ---
const MEMORY_FILE: &str = "memory.json";

fn load_memory_from_disk() -> HashMap<String, String> {
    if let Ok(data) = fs::read_to_string(MEMORY_FILE) {
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        HashMap::new()
    }
}

fn save_memory_to_disk(kv: &HashMap<String, String>) {
    if let Ok(data) = serde_json::to_string_pretty(kv) {
        let _ = fs::write(MEMORY_FILE, data);
    }
}

struct MyState {
    wasi_ctx: WasiCtx,
    table: ResourceTable,
    kv_cache: HashMap<String, String>,
}

impl WasiView for MyState {
    fn table(&mut self) -> &mut ResourceTable { &mut self.table }
    fn ctx(&mut self) -> &mut WasiCtx { &mut self.wasi_ctx }
}

#[async_trait]
impl AgentWorldImports for MyState {
    async fn print_log(&mut self, msg: String) -> wasmtime::Result<()> {
        println!("\x1b[90m[Plugin Log]: {}\x1b[0m", msg); // 灰色输出日志
        Ok(())
    }
}

#[async_trait]
impl local::provider::memory_store::Host for MyState {
    async fn get(&mut self, key: String) -> wasmtime::Result<Option<String>> {
        Ok(self.kv_cache.get(&key).cloned())
    }
    async fn set(&mut self, key: String, value: String) -> wasmtime::Result<()> {
        self.kv_cache.insert(key, value);
        save_memory_to_disk(&self.kv_cache); // 每次设置都自动同步到磁盘
        Ok(())
    }
    async fn get_all(&mut self) -> wasmtime::Result<Vec<(String, String)>> {
        let entries = self.kv_cache.iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        Ok(entries)
    }
    async fn clear(&mut self, key: String) -> wasmtime::Result<()> {
        self.kv_cache.remove(&key);
        save_memory_to_disk(&self.kv_cache);
        Ok(())
    }
}

#[async_trait]
impl local::provider::llm_gateway::Host for MyState {
    async fn ask_model(&mut self, prompt: String) -> wasmtime::Result<String> {
        // --- 核心：从环境变读取所有配置 ---
        let api_key = std::env::var("AI_API_KEY").expect("未设置 AI_API_KEY");
        let base_url = std::env::var("AI_BASE_URL").unwrap_or("https://api.deepseek.com".to_string());
        let model_name = std::env::var("AI_MODEL_NAME").unwrap_or("deepseek-chat".to_string());

        let client = reqwest::Client::new();
        
        // 拼接成标准 OpenAI 格式的 URL
        let url = if base_url.ends_with('/') { 
            format!("{}chat/completions", base_url) 
        } else { 
            format!("{}/chat/completions", base_url) 
        };

        println!("【宿主】正在调用 API: {} (模型: {})", url, model_name);

        let response = client
            .post(url)
            .header("Authorization", format!("Bearer {}", api_key))
            .json(&serde_json::json!({
                "model": model_name,
                "messages": [{"role": "user", "content": prompt}],
                "stream": false
            }))
            .send()
            .await
            .map_err(|e| wasmtime::Error::msg(e.to_string()))?;

        let json: serde_json::Value = response.json().await
            .map_err(|e| wasmtime::Error::msg(e.to_string()))?;

        // 统一解析 OpenAI 兼容格式
        if let Some(content) = json["choices"][0]["message"]["content"].as_str() {
            Ok(content.to_string())
        } else {
            Ok(format!("【错误反馈】: {}", json))
        }
    }
}

async fn load_component(engine: &Engine, path: &str) -> anyhow::Result<Component> {
    let bytes = fs::read(path)?;
    if bytes.starts_with(&[0x00, 0x61, 0x73, 0x6d, 0x0d, 0x00, 0x01, 0x00]) {
        Component::new(engine, &bytes)
    } else {
        let component_bytes = wit_component::ComponentEncoder::default()
            .module(&bytes)?
            .validate(true)
            .encode()?;
        Component::new(engine, &component_bytes)
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut config = Config::new();
    config.wasm_component_model(true);
    config.async_support(true);
    config.consume_fuel(true);
    let engine = Engine::new(&config)?;

    let component = load_component(&engine, "../plugin/target/wasm32-unknown-unknown/release/plugin.wasm").await?;

    // 启动时加载磁盘上的记忆
    let initial_kv = load_memory_from_disk();
    let mut store = Store::new(&engine, MyState {
        wasi_ctx: WasiCtxBuilder::new().inherit_stdout().build(),
        table: ResourceTable::new(),
        kv_cache: initial_kv,
    });

    let mut linker = Linker::new(&engine);
    wasmtime_wasi::add_to_linker_async(&mut linker)?;
    AgentWorld::add_to_linker(&mut linker, |s| s)?;

    let (instance, _) = AgentWorld::instantiate_async(&mut store, &component, &linker).await?;

    println!("\x1b[1;32m--- Wasm Safe Agent 已启动 (输入 'exit' 退出) ---\x1b[0m");

    loop {
        store.set_fuel(1_000_000)?; // 每一轮交互重置燃料
        
        print!("\n\x1b[1;34mYou > \x1b[0m");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input == "exit" || input == "quit" { break; }
        if input.is_empty() { continue; }

        let res = instance.call_run_task(&mut store, input).await?;
        println!("\n\x1b[1;35mAgent > \x1b[0m{}", res);
        println!("\x1b[90m(燃料剩余: {})\x1b[0m", store.get_fuel()?);
    }

    Ok(())
}