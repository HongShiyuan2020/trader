#!/bin/bash

set -euo pipefail

cd 'proj/${PROJ_NAME}'


stop_exist_serverce() {
    
}

install_service() {
sudo tee "${SERVICE_FILE}" << EOF > /dev/null
[Unit]
Description=${DESCRIPTION}
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=${RUN_USER}
WorkingDirectory=${WORK_DIR}
ExecStart=${EXEC_START}
$( [[ -n "${ENV_FILE}" ]] && echo "EnvironmentFile=${ENV_FILE}" )

# 异常退出自动重启
Restart=on-failure
RestartSec=5s

# 提高最大文件描述符限制（适合网络服务）
LimitNOFILE=65535

# 日志直接交由 journald 管理
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target
EOF
}

start_service() {
}



deploy
