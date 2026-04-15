wit_bindgen::generate!({
    world: "agent-world",
    path: "../wit",
});

use crate::local::provider::memory_store;
use crate::local::provider::llm_gateway;

struct MyAgent;

impl Guest for MyAgent {
    fn run_task(input: String) -> String {
        // 1. 加载所有记忆，构建清晰的上下文
        let all_memories = memory_store::get_all();
        let mut memory_context = String::new();
        for (k, v) in all_memories {
            memory_context.push_str(&format!("- {}: {}\n", k, v));
        }

        // 2. 更加冷酷、直接的 System Prompt
        let system_prompt = format!(
            "你是运行在 Wasm 沙箱的专业 Agent。

【当前记忆库】
{}

【行为准则】
1. 记忆持久化：只有当用户提供明确的、长期的计划或个人信息变更时，才使用 [SAVE:key=value]。
2. 严禁乱存：如果只是在回答问题或用户未提供新信息，严禁使用 SAVE 标签。
3. 严禁乱删：只有用户明确说'忘记'、'取消'或'不做了'时，才使用 [DELETE:key]。严禁删除用户的姓名或基础信息！
4. 标签格式：必须严格遵守 [SAVE:key=value] 或 [DELETE:key]，不得有空格。

用户当前请求：{}",
            if memory_context.is_empty() { "（记忆库为空）".to_string() } else { memory_context },
            input
        );

        let mut final_answer = llm_gateway::ask_model(&system_prompt);

        // --- 3. 增强型协议解析逻辑 ---
        
        // 解析 SAVE
        while let Some(start) = final_answer.find("[DELETE:") {
            if let Some(end_offset) = final_answer[start..].find(']') {
                let end = start + end_offset;
                let full_tag = final_answer[start..end + 1].to_string();
                let key_to_del = full_tag[8..full_tag.len() - 1].trim();
                
                if key_to_del != "user_name" {
                    memory_store::clear(key_to_del);
                    print_log(&format!("【磁盘抹除】 {}", key_to_del));
                }
                final_answer = final_answer.replace(&full_tag, "");
            } else { break; }
        }

        // 【关键点 2】：后处理 SAVE，确保新数据覆盖成功
        while let Some(start) = final_answer.find("[SAVE:") {
            if let Some(end_offset) = final_answer[start..].find(']') {
                let end = start + end_offset;
                let full_tag = final_answer[start..end + 1].to_string();
                let content = &full_tag[6..full_tag.len() - 1];
                
                if let Some((k, v)) = content.split_once('=') {
                    let key = k.trim();
                    let val = v.trim();
                    // 过滤掉 AI 举例时的幻觉数据
                    if !val.contains("示例") && !val.contains("下午3点体检") {
                        memory_store::set(key, val);
                        print_log(&format!("【磁盘写入】 {} = {}", key, val));
                    }
                }
                final_answer = final_answer.replace(&full_tag, "");
            } else { break; }
        }

        final_answer.trim().to_string()
    }
}

export!(MyAgent);