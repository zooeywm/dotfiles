#!/usr/bin/env bash
# 把第三方技能包装进 DSH 的技能根目录。
#
#   ~/.dsh/vendor/<repo>   两个上游仓库的浅克隆（git pull 即可升级）
#   ~/.dsh/skills/<name>   逐个技能目录的软链接（DSH 只扫一层，不递归）
#
# 选装范围：
#   blender-skills  —— .claude/skills/ 下全部 94 个技能（不含 references/）
#   gamedev         —— router + disciplines + genres + workflows + 唯一引擎 Bevy
# 引擎之所以只留 Bevy：技能目录会把每条 description 都塞进上下文，装 12 个引擎太贵。
# 需要别的引擎时改下面的 GAMEDEV_ENGINES 再跑一遍。
#
# 用法：./install-skills.sh [--prune]
set -euo pipefail

DSH_HOME="${DSH_HOME:-$HOME/.dsh}"
VENDOR="$DSH_HOME/vendor"
SKILLS="$DSH_HOME/skills"

BLENDER_REPO="https://github.com/arjun988/blender-skills.git"
GAMEDEV_REPO="https://github.com/gamedev-skills/awesome-gamedev-agent-skills.git"

# gamedev 里非引擎的通用类别，全要
GAMEDEV_CATEGORIES="disciplines genres workflows"
# 只装这些引擎的技能目录（skills/<类别>/<名字>）
GAMEDEV_ENGINES="other-engines/bevy-ecs"

mkdir -p "$VENDOR" "$SKILLS"

fetch() {
    local url="$1" dir="$VENDOR/$(basename "$1" .git)"
    if [ -d "$dir/.git" ]; then
        echo "==> 更新 $(basename "$dir")"
        git -C "$dir" pull --ff-only --depth 1 -q || echo "    更新失败，沿用本地版本"
    else
        echo "==> 克隆 $(basename "$dir")"
        git clone --depth 1 -q "$url" "$dir"
    fi
}

link_skill() {
    local src="$1" name
    [ -f "$src/SKILL.md" ] || return 0
    name="$(basename "$src")"
    if [ -e "$SKILLS/$name" ] && [ ! -L "$SKILLS/$name" ]; then
        echo "    跳过 $name：目标已存在且不是本脚本建的链接"
        return 0
    fi
    ln -sfn "$src" "$SKILLS/$name"
}

fetch "$BLENDER_REPO"
fetch "$GAMEDEV_REPO"

for dir in "$VENDOR/blender-skills/.claude/skills"/*/; do
    link_skill "${dir%/}"
done

GAMEDEV="$VENDOR/awesome-gamedev-agent-skills"
link_skill "$GAMEDEV/router"
for cat in $GAMEDEV_CATEGORIES; do
    for dir in "$GAMEDEV/skills/$cat"/*/; do
        link_skill "${dir%/}"
    done
done
for engine in $GAMEDEV_ENGINES; do
    link_skill "$GAMEDEV/skills/$engine"
done

# 清掉指向 vendor 但上游已删除的技能链接
if [ "${1:-}" = "--prune" ]; then
    for link in "$SKILLS"/*; do
        [ -L "$link" ] || continue
        case "$(readlink -f "$link")" in
            "$VENDOR"/*) [ -e "$(readlink -f "$link")" ] || rm -v "$link" ;;
        esac
    done
fi

echo "==> 当前技能根 $SKILLS：$(find -L "$SKILLS" -maxdepth 2 -name SKILL.md | wc -l) 个"
