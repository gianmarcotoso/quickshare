#!/usr/bin/env bash
# Avvia quickshare sull'IP dell'hotspot (scripts/hotspot.sh start) con il captive portal.
# Inoltra la porta 80 (i controlli di connettività dei telefoni) a quickshare e, con firewalld, ne apre
# la porta: solo sull'hotspot e solo a runtime, con firewalld o, senza, con una tabella nftables propria.
# Tutto viene tolto all'uscita.
# Uso: scripts/serve.sh [--config <file>] [--port <porta>]
#      le opzioni passano a quickshare; binario da QUICKSHARE_BIN, accanto allo script, dal PATH o ./quickshare
set -euo pipefail

HOTSPOT_CON=quickshare-hotspot
PORTAL_PORT=80
NFT_TABLE=quickshare

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [[ -n "${QUICKSHARE_BIN:-}" ]]; then
  BIN="$QUICKSHARE_BIN"
elif [[ -x "$HERE/quickshare" ]]; then
  BIN="$HERE/quickshare"
else
  BIN="$(command -v quickshare || echo ./quickshare)"
fi
CONFIG="${QUICKSHARE_CONFIG:-config.ini}"
port=""

die() { echo "ERRORE: $*" >&2; exit 1; }

args=("$@")
while (($#)); do
  case "$1" in
    --config) CONFIG="${2:-}"; shift ;;
    --config=*) CONFIG="${1#*=}" ;;
    --port) port="${2:-}"; shift ;;
    --port=*) port="${1#*=}" ;;
    --bind | --bind=*) die "serve.sh ascolta sempre sull'IP dell'hotspot: --bind non è ammesso" ;;
  esac
  shift
done

ini() {
  [[ -f "$CONFIG" ]] || return 0
  awk -F= -v section="$1" -v key="$2" '
    /^\[.*\]$/ { current = substr($0, 2, length($0) - 2); next }
    current == section && $1 == key { sub(/^[^=]*=/, ""); gsub(/^[ \t"]+|[ \t"]+$/, ""); print; exit }
  ' "$CONFIG"
}

hotspot_ip() {
  nmcli -g IP4.ADDRESS con show "$HOTSPOT_CON" 2>/dev/null | awk -F'[/ ]' 'NR == 1 && $1 != "" {print $1}' || true
}

[[ -x "$BIN" ]] || die "binario non trovato: $BIN"

bind="$(hotspot_ip)"
[[ -n "$bind" ]] || die "l'hotspot $HOTSPOT_CON non è attivo: avviarlo con scripts/hotspot.sh start"
echo "IP di ascolto: $bind (hotspot $HOTSPOT_CON)"
args+=(--bind "$bind" --captive-portal)

[[ -n "$port" ]] || port="$(ini Server Port)"
port="${port:-3030}"
port_zone=""
forward_zone=""
nft_table=""
forward="port=$PORTAL_PORT:proto=tcp:toport=$port"

ifc="$(ip -4 -o addr show | awk -v ip="$bind" '!found && $4 ~ "^"ip"/" {print $2; found=1}')"
[[ -n "$ifc" ]] || die "nessuna interfaccia con IP $bind: l'hotspot è attivo?"

close_firewall() {
  if [[ -n "$forward_zone" ]]; then
    sudo firewall-cmd --zone="$forward_zone" --remove-forward-port="$forward" >/dev/null &&
      echo "Inoltro della porta $PORTAL_PORT/tcp tolto dalla zona $forward_zone."
  fi
  if [[ -n "$port_zone" ]]; then
    sudo firewall-cmd --zone="$port_zone" --remove-port="$port/tcp" >/dev/null &&
      echo "Porta $port/tcp chiusa nella zona $port_zone."
  fi
  if [[ -n "$nft_table" ]]; then
    sudo nft delete table ip "$nft_table" &&
      echo "Inoltro della porta $PORTAL_PORT/tcp tolto (tabella nftables $nft_table)."
  fi
}
trap close_firewall EXIT

if systemctl is-active -q firewalld 2>/dev/null; then
  zone="$(firewall-cmd --get-zone-of-interface="$ifc" 2>/dev/null || firewall-cmd --get-default-zone)"
  if firewall-cmd --zone="$zone" --query-port="$port/tcp" >/dev/null 2>&1; then
    echo "Porta $port/tcp già aperta nella zona $zone: non verrà chiusa."
  else
    sudo firewall-cmd --zone="$zone" --add-port="$port/tcp" >/dev/null
    port_zone="$zone"
    echo "Porta $port/tcp aperta nella zona $zone ($ifc), solo runtime."
  fi
  if firewall-cmd --zone="$zone" --query-forward-port="$forward" >/dev/null 2>&1; then
    echo "Porta $PORTAL_PORT/tcp già inoltrata alla $port nella zona $zone: l'inoltro non verrà tolto."
  else
    sudo firewall-cmd --zone="$zone" --add-forward-port="$forward" >/dev/null
    forward_zone="$zone"
    echo "Porta $PORTAL_PORT/tcp inoltrata alla $port nella zona $zone, solo runtime (captive portal)."
  fi
elif command -v nft >/dev/null; then
  sudo nft delete table ip "$NFT_TABLE" 2>/dev/null || true
  sudo nft -f - <<NFT
table ip $NFT_TABLE {
  chain prerouting {
    type nat hook prerouting priority dstnat;
    iifname "$ifc" tcp dport $PORTAL_PORT redirect to :$port
  }
}
NFT
  nft_table="$NFT_TABLE"
  echo "Porta $PORTAL_PORT/tcp inoltrata alla $port su $ifc con nftables (tabella $NFT_TABLE), solo runtime (captive portal)."
else
  echo "ATTENZIONE: né firewalld né nft disponibili: la porta $PORTAL_PORT non viene inoltrata e il captive portal non si apre da solo." >&2
fi

trap ':' INT TERM

status=0
"$BIN" "${args[@]}" || status=$?
exit "$status"
