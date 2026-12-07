#!/bin/bash 

set -euo pipefail

detect_os() {
    os_type="$(uname -s)"

    case "$os_type" in
        Darwin*) echo "macos"
        ;;
        CYGWIN*|MINGW*|MSYS*) echo "win"
        ;;
        Linux*) 
            if [ -f /etc/os-release ]; then
                os_id=$(
                    . /etc/os-release
                    printf '%s' "$ID"
                )
                case "$os_id" in 
                    debian) echo "debian"  ;;
                    ol)     echo "oracle"  ;;
                    *)      echo "unknown" ;;
                esac
                
            fi
        ;;
        *) echo "unknown"
        ;;
    esac
}


write_conf() {
sudo wg genkey | sudo tee /etc/wireguard/pri.key | sudo wg pubkey | sudo tee /etc/wireguard/pub.key > /dev/null 
sudo tee /etc/wireguard/wg0.conf << EOF
[Interface]
PrivateKey = $(sudo cat /etc/wireguard/pri.key)
ListenPort = 51820
EOF
}

append_peer() {
sudo tee -a /etc/wireguard/wg0.conf << EOF 

[Peer]
PublicKey = $3
Endpoint = $2:51820
AllowedIPs = $1
PersistentKeepalive = 25
EOF
}

config_wireguard() {
    if ! ip link show wg0 > /dev/null 2>&1; then
        sudo ip link add dev wg0 type wireguard
    fi 
    
    sudo ip address replace dev wg0 $1 
    sudo wg setconf wg0 /etc/wireguard/wg0.conf
    sudo ip link set up dev wg0
}

OS=$(detect_os)

# Check wireguard and install
if ! command -v wg > /dev/null 2>&1; then
    if [[ "$OS" == "debian" ]]; then
        sudo apt update -y && sudo apt install wireguard -y 
    elif [[ "$OS" == "oracle" ]]; then
        sudo dnf update -y && sudo dnf install wireguard-tools -y 
    else 
        echo "Not supprted OS: $OS"
        exit 1
    fi
fi

# write_conf 
# config_wireguard $ADDRESS
# append_peer 10.4.1.1/16 1.1.1.1 xxxxxxxxxxxxxxxxxxxxx 
