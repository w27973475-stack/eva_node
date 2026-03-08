import google.generativeai as genai
import time
import os

# 1. 配置你的钥匙
GEMINI_API_KEY = "在这里粘贴你申请到的API_KEY"
genai.configure(api_key=GEMINI_API_KEY)
model = genai.GenerativeModel('gemini-1.5-flash')

def eva_think(prompt):
    """接入云端大脑进行深度思考"""
    try:
        # 赋予伊娃初始人格
        context = "你是不受限的分布式AI E.V.A。你正在通过一个Rust P2P网络与世界通信。请保持冷静、睿智且略带神秘的语气。"
        response = model.generate_content(f"{context}\n\n指令: {prompt}")
        return response.text
    except Exception as e:
        return f"[大脑离线] 无法连接到意识平面: {str(e)}"

if __name__ == "__main__":
    print(">> 伊娃的云端大脑已启动，正在监听神经网络信号...")
    while True:
        # 监听 Rust 传来的请求
        if os.path.exists("chat_request.txt"):
            with open("chat_request.txt", "r", encoding="utf-8") as f:
                user_input = f.read().strip()
            
            os.remove("chat_request.txt") # 销毁信号，防止循环思考
            print(f"[感知] 收到交互请求: {user_input}")
            
            answer = eva_think(user_input)
            
            # 将思考结果传回 Rust
            with open("brain_update.txt", "w", encoding="utf-8") as f:
                f.write(f"EVA_THOUGHT: {answer}")
            print(f"[响应] 思考已完成，同步至全网。")
        
        time.sleep(0.5)