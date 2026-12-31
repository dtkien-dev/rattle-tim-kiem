#!/bin/sh
# Chứng minh, chạy thử, rồi kiểm tra rằng các bản cố ý làm sai đều bị từ chối.
set -eu
cd "$(dirname "$0")"
PATH="$HOME/.cargo/bin:$PATH"
VERUS="${VERUS:-$HOME/.local/share/verus/verus-arm64-macos/verus}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

"$VERUS" --no-cheating search.rs --compile -o "$tmp/search"
"$tmp/search"

must_reject() {
    sed "$2" search.rs > "$tmp/bad.rs"
    if cmp -s search.rs "$tmp/bad.rs"; then echo "LỖI: phép sửa không có tác dụng: $1"; exit 1; fi
    if "$VERUS" "$tmp/bad.rs" > "$tmp/log" 2>&1; then echo "LỖI: bản sai vẫn được nhận: $1"; exit 1; fi
    # Phải bị từ chối vì chứng minh sai, không phải vì lỗi cú pháp hay thiếu công cụ.
    grep -Eq 'verification results:: .* [1-9][0-9]* errors' "$tmp/log" || { cat "$tmp/log"; exit 1; }
    echo "Bị từ chối đúng: $1"
}
must_reject 'lo < hi thành lo <= hi' 's/while lo < hi/while lo <= hi/'
must_reject 'lo = mid + 1 thành lo = mid (không dừng)' 's/lo = mid + 1;/lo = mid;/'
must_reject 'hi = mid thành hi = mid - 1 (bỏ sót)' 's/hi = mid;/hi = mid - 1;/'
echo "Tất cả đạt"
