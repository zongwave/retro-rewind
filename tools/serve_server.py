#!/usr/bin/env python3
"""games 静态服务：python http.server + Cache-Control: no-cache。
没有这个头时 Chrome 会启发式缓存 index.html/bundle（窗口可达数小时），
导致手机长时间拿不到新 patch（实测踩坑：静音钮修复推送后手机仍跑旧版）。
no-cache 每次带 If-Modified-Since 协商，304 代价可忽略。"""
import functools, http.server, os, sys

DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))  # repo root

class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()

if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8080
    http.server.ThreadingHTTPServer(
        ("0.0.0.0", port), functools.partial(Handler, directory=DIR)
    ).serve_forever()
