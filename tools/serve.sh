#!/usr/bin/env bash
# 游戏驿站 Web 服务 —— 本地服务（仓库根目录静态站点）
# 用法: ./tools/serve.sh start|stop|status   (换端口: GAMES_PORT=8081 ./tools/serve.sh start)
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PORT="${GAMES_PORT:-8080}"
PIDFILE="$ROOT/.httpd.pid"
LOG="$ROOT/logs/httpd.log"
mkdir -p "$ROOT/logs"

start(){
  if [ -f "$PIDFILE" ] && kill -0 "$(cat "$PIDFILE" 2>/dev/null)" 2>/dev/null; then
    echo "已在运行 PID=$(cat "$PIDFILE")"; return
  fi
  setsid python3 "$ROOT/tools/serve_server.py" "$PORT" \
    </dev/null >>"$LOG" 2>&1 &
  echo $! > "$PIDFILE"
  sleep 1
  echo "已启动 PID=$(cat "$PIDFILE")  http://localhost:$PORT/"
}
stop(){
  if [ -f "$PIDFILE" ]; then
    kill "$(cat "$PIDFILE")" 2>/dev/null && echo "已停止"
    : > "$PIDFILE"
  else echo "未在运行"; fi
}
status(){
  if [ -f "$PIDFILE" ] && kill -0 "$(cat "$PIDFILE" 2>/dev/null)" 2>/dev/null; then
    echo "运行中 PID=$(cat "$PIDFILE")  http://localhost:$PORT/"
  else echo "未运行"; fi
}
case "${1:-status}" in
  start|stop|status) "$1" ;;
  *) echo "用法: $0 start|stop|status"; exit 1 ;;
esac
