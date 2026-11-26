#!/usr/bin/env bash
# fetch-grammar.sh —— 按锁定版本从 GitHub 只抓上游语法定义文件。
#
# 不做的事：不跑 bison/lemon、不改任何 *_gen.rs、不自动追最新版。
# 生成流程仍由 regen 负责（见 docs/UPSTREAM-GRAMMAR.md）。
#
# 用法：
#   scripts/fetch-grammar.sh [选项] [dialect...]
#
#   dialect        sqlite | pg | mysql | all（缺省 all）
#   --check        只校验本地与锁定 ref 是否一致，不写文件；有漂移/缺失则退出 1
#   --force        即使本地已一致也重新落盘
#   --stage S      core（缺省）| ast | all
#   --ref D=REF    临时覆盖某方言的 ref（例：--ref pg=REL_16_17）
#   --dest DIR     目标根目录（缺省 crates/dendro-parse/grammar）
#   --list         列出锁定表后退出
#   -h, --help     本帮助
#
# 例：
#   scripts/fetch-grammar.sh --check sqlite pg
#   scripts/fetch-grammar.sh pg
#   scripts/fetch-grammar.sh --stage ast pg
#   scripts/fetch-grammar.sh --ref pg=REL_16_17 pg
#
# 依赖：curl 或 wget；sha256sum 或 shasum；cmp。

set -euo pipefail

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
CRATE_DIR=$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)
DEFAULT_DEST="$CRATE_DIR/grammar"
MANIFEST="$DEFAULT_DEST/upstreams.tsv"

die() { printf 'fetch-grammar: %s\n' "$*" >&2; exit 1; }
usage() {
    cat <<'EOF'
fetch-grammar.sh —— 按锁定版本从 GitHub 只抓上游语法定义文件。

用法：
  scripts/fetch-grammar.sh [选项] [dialect...]

  dialect        sqlite | pg | mysql | all（缺省 all）
  --check        只校验本地与锁定 ref 是否一致，不写文件；有漂移/缺失则退出 1
  --force        即使本地已一致也重新落盘
  --stage S      core（缺省）| ast | all
  --ref D=REF    临时覆盖某方言的 ref（例：--ref pg=REL_16_17）
  --dest DIR     目标根目录（缺省 crates/dendro-parse/grammar）
  --list         列出锁定表后退出
  -h, --help     本帮助

例：
  scripts/fetch-grammar.sh --check sqlite pg
  scripts/fetch-grammar.sh pg
  scripts/fetch-grammar.sh --stage ast pg
  scripts/fetch-grammar.sh --ref pg=REL_16_17 pg

依赖：curl 或 wget；sha256sum 或 shasum；cmp。
EOF
}

dest=$DEFAULT_DEST
stage=core
check=0
force=0
list_only=0
dialects=()
declare -A ref_override=()

while [ $# -gt 0 ]; do
    case $1 in
        --check) check=1 ;;
        --force) force=1 ;;
        --list) list_only=1 ;;
        --stage)
            [ $# -ge 2 ] || die "--stage 需要参数（core|ast|all）"
            stage=$2; shift ;;
        --stage=*) stage=${1#*=} ;;
        --ref)
            [ $# -ge 2 ] || die "--ref 需要参数（DIALECT=REF）"
            [[ $2 == *=* ]] || die "--ref 格式应为 DIALECT=REF：$2"
            ref_override[${2%%=*}]=${2#*=}; shift ;;
        --ref=*)
            pair=${1#*=}
            [[ $pair == *=* ]] || die "--ref 格式应为 DIALECT=REF：$1"
            ref_override[${pair%%=*}]=${pair#*=} ;;
        --dest)
            [ $# -ge 2 ] || die "--dest 需要参数"
            dest=$2; shift ;;
        --dest=*) dest=${1#*=} ;;
        -h|--help) usage; exit 0 ;;
        -*) die "未知选项 $1（--help 查看用法）" ;;
        *) dialects+=("$1") ;;
    esac
    shift
done

case $stage in
    core|ast|all) ;;
    *) die "非法 --stage '$stage'（core|ast|all）" ;;
esac

[ -f "$MANIFEST" ] || die "缺少锁定表 $MANIFEST"

if [ "$list_only" -eq 1 ]; then
    printf '%-7s %-16s %-6s %-22s %s\n' DIALECT REF STAGE LOCAL UPSTREAM
    while IFS=$'\t' read -r d ref repo st path local; do
        case $d in ''|'#'*) continue ;; esac
        [ -n "${local:-}" ] || die "锁定表格式错误（缺列）：$d $ref $repo $st $path"
        printf '%-7s %-16s %-6s %-22s %s/%s/%s\n' "$d" "$ref" "$st" "$local" "$repo" "$ref" "$path"
    done < "$MANIFEST"
    exit 0
fi

# 校验并应用 --ref 覆盖
for d in "${!ref_override[@]}"; do
    [[ $d =~ ^[a-z]+$ ]] || die "--ref 方言名非法：$d"
    [[ ${ref_override[$d]} =~ ^[A-Za-z0-9._-]+$ ]] || die "--ref 的 ref 非法：${ref_override[$d]}"
    grep -q "^$d"$'\t' "$MANIFEST" || die "--ref 指定了锁定表中不存在的方言：$d"
done

selected_dialect() {
    local want=$1 d
    if [ ${#dialects[@]} -eq 0 ]; then return 0; fi
    for d in "${dialects[@]}"; do
        [ "$d" = all ] && return 0
        [ "$d" = "$want" ] && return 0
    done
    return 1
}

stage_matches() {
    case $stage in
        all) return 0 ;;
        *) [ "$1" = "$stage" ] ;;
    esac
}

if command -v curl >/dev/null 2>&1; then
    downloader=curl
elif command -v wget >/dev/null 2>&1; then
    downloader=wget
else
    die "需要 curl 或 wget"
fi

if command -v sha256sum >/dev/null 2>&1; then
    hash_file() { sha256sum "$1" | cut -c1-16; }
elif command -v shasum >/dev/null 2>&1; then
    hash_file() { shasum -a 256 "$1" | cut -c1-16; }
else
    die "需要 sha256sum 或 shasum"
fi

tmp_root=$(mktemp -d "${TMPDIR:-/tmp}/dendro-grammar.XXXXXX")
trap 'rm -rf "$tmp_root"' EXIT

download() { # url out
    local url=$1 out=$2
    if [ "$downloader" = curl ]; then
        curl -fsSL --retry 3 --retry-delay 1 --connect-timeout 15 --max-time 300 \
            -o "$out" "$url"
    else
        wget -q --tries=3 --timeout=30 -O "$out" "$url"
    fi
}

# 先全部下载到临时目录并校验；任何失败都不落盘（避免半更新状态）。
tmp_files=()
dst_files=()
labels=()
urls=()
hashes=()

while IFS=$'\t' read -r d ref repo st path local; do
    case $d in ''|'#'*) continue ;; esac
    [ -n "${local:-}" ] || die "锁定表格式错误（缺列）：$d $ref $repo $st $path"
    selected_dialect "$d" || continue
    stage_matches "$st" || continue

    [[ $repo =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]] || die "repo 非法：$repo"
    [[ $path =~ ^[A-Za-z0-9._/-]+$ ]] || die "upstream_path 非法：$path"
    [[ $local =~ ^[A-Za-z0-9._-]+$ ]] || die "local_name 非法：$local"

    ref=${ref_override[$d]:-$ref}
    [[ $ref =~ ^[A-Za-z0-9._-]+$ ]] || die "ref 非法：$ref"

    url="https://raw.githubusercontent.com/$repo/$ref/$path"
    tmp="$tmp_root/$d-$local"
    if ! download "$url" "$tmp"; then
        die "下载失败：$url"
    fi
    [ -s "$tmp" ] || die "下载为空：$url"
    if head -c 512 "$tmp" | grep -qiE '<!doctype|<html'; then
        die "下载内容像 HTML 错误页：$url"
    fi

    tmp_files+=("$tmp")
    dst_files+=("$dest/$d/$local")
    labels+=("$d/$local")
    urls+=("$url")
    hashes+=("$(hash_file "$tmp")")
done < "$MANIFEST"

[ ${#tmp_files[@]} -gt 0 ] || die "没有匹配的文件（检查 dialect/stage）"

if [ "$check" -eq 1 ]; then
    bad=0
    for i in "${!tmp_files[@]}"; do
        dst=${dst_files[$i]}
        if [ ! -f "$dst" ]; then
            printf 'MISSING  %-24s %s\n' "${labels[$i]}" "${hashes[$i]}"
            bad=$((bad + 1))
        elif cmp -s "${tmp_files[$i]}" "$dst"; then
            printf 'ok       %-24s %s\n' "${labels[$i]}" "${hashes[$i]}"
        else
            printf 'DRIFT    %-24s local=%s upstream=%s\n' \
                "${labels[$i]}" "$(hash_file "$dst")" "${hashes[$i]}"
            bad=$((bad + 1))
        fi
    done
    if [ "$bad" -ne 0 ]; then
        printf '校验失败：%d 个文件缺失或有漂移（未写盘）\n' "$bad" >&2
        exit 1
    fi
    printf '校验通过：%d 个文件与锁定 ref 一致\n' "${#tmp_files[@]}"
    exit 0
fi

changed=0
same=0
for i in "${!tmp_files[@]}"; do
    dst=${dst_files[$i]}
    dir=$(dirname -- "$dst")
    mkdir -p "$dir"
    if [ "$force" -eq 0 ] && [ -f "$dst" ] && cmp -s "${tmp_files[$i]}" "$dst"; then
        printf 'same     %-24s %s\n' "${labels[$i]}" "${hashes[$i]}"
        same=$((same + 1))
        continue
    fi
    action=new
    [ -f "$dst" ] && action=update
    cp -- "${tmp_files[$i]}" "$dst.tmp.$$"
    mv -f -- "$dst.tmp.$$" "$dst"
    printf '%-8s %-24s %s\n' "$action" "${labels[$i]}" "${hashes[$i]}"
    changed=$((changed + 1))
done

printf '完成：%d 个文件写入，%d 个未变（%s）\n' "$changed" "$same" "$dest"
