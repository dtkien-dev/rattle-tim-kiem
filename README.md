# Tìm kiếm nhị phân có chứng minh

**Mục tiêu:** viết hàm tìm kiếm nhị phân mà compiler xác nhận luôn đúng.

**Trạng thái:** đã chứng minh xong bằng [Verus](https://github.com/verus-lang/verus) (`search.rs`), chạy được trên Mac ARM. Bản Rattle vẫn hoãn vì cần máy Linux x86-64.

## Chạy bản Verus

```sh
./check.sh
```

Lệnh này chứng minh, chạy thử, rồi cố ý làm sai code ba kiểu và kiểm tra cả ba đều bị từ chối.

Cần Verus 0.2026.12.27.fb52791 ở `~/.local/share/verus/verus-arm64-macos` (hoặc đặt biến `VERUS` trỏ tới file chạy) và Rust 1.100.1: `rustup toolchain install 1.100.1 --profile minimal`.

## Kế hoạch gốc cho Rattle

**Học được:** `requires`, `ensures`, bất biến vòng lặp, chứng minh dừng.

**Folder code:** `~/source-code/rattle-tim-kiem`

**Cần trước:** môi trường Rattle đã dựng (phần 3 của dự án `ledger`).

## Điều cần chứng minh

- **Đầu vào:** mảng `u64` đã sắp xếp tăng dần.
- **Trả `Some(i)`:** `i` nằm trong mảng và phần tử thứ `i` bằng giá trị cần tìm.
- **Trả `None`:** không phần tử nào bằng giá trị cần tìm.
- Hàm luôn dừng.

## Các bước

1. Đọc `rattle/docs/GUIDE.md`, `antt/docs/primer.md` và mẫu `rattle/tests/programs/vec`.
2. Viết bản chạy được, chưa có contract. Tính điểm giữa bằng `lo + (hi - lo) / 2` để không tràn số.
3. Chứng minh chỉ số luôn hợp lệ.
4. Chứng minh trường hợp `Some`.
5. Chứng minh trường hợp `None`, khó nhất: giá trị cần tìm không nằm ngoài đoạn `[lo, hi)` đang xét.
6. Chứng minh đoạn đang xét luôn ngắn lại, nên hàm dừng.

## Kiểm tra

- Build bình thường, không dùng `--unproved` hay `proved = False`, không thêm axiom.
- Cố ý sửa `<` thành `<=` ở điều kiện vòng lặp: bản build phải bị từ chối.
- Chạy thử mảng rỗng, một phần tử, phần tử đầu và cuối.

**Nếu bế tắc:** dừng ở bước đã chứng minh được và ghi rõ phần nào chưa chứng minh.
