Để dự án của bạn trông chuyên nghiệp và dễ hiểu (ngay cả khi nó chỉ là một bản demo đơn giản), file `README.md` cần cung cấp đủ thông tin từ cách cài đặt đến cách tương tác.

Dưới đây là nội dung file `README.md` được thiết kế chuẩn chỉnh cho hợp đồng thông minh Voting trên Stellar:

---

```markdown
# 🗳️ Simple Voting Smart Contract (Stellar Soroban)

Đây là một hợp đồng thông minh (Smart Contract) đơn giản được xây dựng trên nền tảng **Stellar Soroban**. Hợp đồng cho phép người dùng bỏ phiếu cho một đề xuất duy nhất và đảm bảo mỗi ví chỉ được bỏ phiếu một lần.

## ✨ Tính năng
* **Bỏ phiếu công bằng:** Mỗi địa chỉ ví (`Address`) chỉ có thể thực hiện bỏ phiếu 1 lần duy nhất.
* **Xác thực bảo mật:** Sử dụng cơ chế `require_auth()` của Stellar để đảm bảo không ai có thể bỏ phiếu hộ người khác.
* **Lưu trữ vĩnh viễn:** Kết quả bỏ phiếu được lưu trữ trong `Persistent Storage`.

## 🛠️ Yêu cầu hệ thống
Để chạy được project này, bạn cần cài đặt:
* [Rust](https://www.rust-lang.org/tools/install)
* [Soroban CLI](https://soroban.stellar.org/docs/install-cli)
* Target `wasm32-unknown-unknown`: 
    ```bash
    rustup target add wasm32-unknown-unknown
    ```

## 🚀 Hướng dẫn sử dụng

### 1. Biên dịch (Build)
Chạy lệnh sau để tạo file `.wasm`:
```bash
soroban contract build
```

### 2. Triển khai (Deploy)
Triển khai hợp đồng lên mạng **Testnet**:
```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/voting_contract.wasm \
  --source alice \
  --network testnet
```
*(Thay `alice` bằng tên định danh ví của bạn)*

### 3. Tương tác với Hợp đồng

#### Bỏ phiếu (Vote)
Để bỏ phiếu "Đồng ý" (`true`):
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- \
  vote --voter alice --approve true
```

#### Xem kết quả (Get Score)
Kiểm tra tổng điểm hiện tại (Số dương = Đồng ý nhiều hơn, Số âm = Phản đối nhiều hơn):
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- \
  get_score
```

## 📝 Cấu trúc Code
* `vote`: Hàm chính để thực hiện bỏ phiếu. Kiểm tra xem người dùng đã tồn tại trong Storage chưa trước khi cộng điểm.
* `get_score`: Hàm đọc (read-only) để lấy trạng thái hiện tại của cuộc bầu chọn.

## ⚖️ Giấy phép
Dự án này được cung cấp cho mục đích học tập và tham khảo.
```

---

### Một vài lưu ý nhỏ cho bạn:
* **CONTRACT_ID**: Sau khi bạn chạy lệnh `deploy`, hệ thống sẽ trả về một chuỗi ký tự dài (ID của hợp đồng). Bạn hãy copy ID đó để thay vào các lệnh gọi hàm.
* **Lưu trữ**: Trong code mình dùng `persistent()` storage, loại này sẽ tốn phí lưu trữ (rent) trên Stellar nhưng dữ liệu sẽ không bao giờ bị xóa trừ khi hết hạn phí.

Bạn có muốn mình viết thêm một đoạn mã **Unit Test** để bạn có thể chạy thử ngay trên máy tính mà không cần tốn phí Testnet không?