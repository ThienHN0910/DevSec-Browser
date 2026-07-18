# Danh Sách Tính Năng Của DevSec-Browser (Phiên bản Burp Suite)

Tài liệu này tổng hợp toàn bộ các tính năng hiện có của **DevSec-Browser**, tập trung vào khả năng duyệt web bảo mật và phân tích/kiểm thử lưu lượng HTTP tương tự như Burp Suite.

---

## 1. Môi Trường Duyệt Web Bảo Mật (Hardened Browser Sandbox)
* **Duyệt web đa tab:** Cho phép người dùng mở nhiều tab trình duyệt song song trong một giao diện duy nhất, hỗ trợ đóng tab bằng nút đóng (&times;) trên từng tab.
* **Cơ chế HTML Proxy & Base Tag:** Khắc phục lỗi hiển thị trang web bằng cách sử dụng backend Rust tải HTML, tự động chèn thẻ `<base>` để giải quyết triệt để lỗi chặn hiển thị do header bảo mật `X-Frame-Options` hoặc chính sách CSP `frame-ancestors` của trang web đích.
* **User-Agent kiên cố hóa:** Thiết lập User-Agent tùy biến (`DevSec-Browser/1.0 Hardened`) ngăn chặn rò rỉ thông tin nền tảng thật của người dùng.
* **Chặn tên miền độc hại/quảng cáo (Ad/Tracker Blocker):** Tích hợp kiểm tra tên miền (DNS Blacklist) trên backend trước khi chuyển hướng. Ngăn chặn người dùng truy cập các mạng quảng cáo và theo dõi lớn như `doubleclick.net`, `googlesyndication.com`, `facebook.net`, `ads.twitter.com`.

---

## 2. Công Cụ Phân Tích Lưu Lượng HTTP (HTTP History - Tương tự Burp Suite)
* **Ghi nhận lịch sử HTTP (HTTP Traffic Logger):**
  * Tự động ghi lại toàn bộ các yêu cầu HTTP được thực hiện qua cơ chế proxy của trình duyệt.
  * Hiển thị bảng tổng quan trực quan: Thời gian, Phương thức (GET, POST...), URL đích và Mã trạng thái phản hồi (Status Code).
* **Trình xem chi tiết bản ghi (Request/Response Viewer):**
  * Hỗ trợ click vào một bản ghi bất kỳ để xem toàn bộ thông tin chi tiết.
  * Hiển thị đầy đủ Request Headers, Request Body.
  * Hiển thị đầy đủ Response Headers, Response Body nhận được từ máy chủ.
  * Cho phép xóa lịch sử (Clear History) để dọn dẹp không gian phân tích.

---

## 3. Trình Gửi Lại Yêu Cầu Tùy Biến (Request Repeater - Tương tự Burp Suite)
* **Soạn thảo và Gửi lại yêu cầu (HTTP Request Composer):**
  * Cho phép gửi nhanh một yêu cầu bất kỳ từ bảng lịch sử HTTP History sang công cụ Repeater bằng nút **Send to Repeater**.
  * Chỉnh sửa thủ công mọi thông số của request:
    * Phương thức HTTP (GET, POST, PUT, DELETE, PATCH, HEAD).
    * URL đích.
    * Danh sách các Header tùy chỉnh (dạng Key-Value).
    * Request Body (phù hợp cho các yêu cầu POST/PUT chứa dữ liệu).
* **Phân tích kết quả phản hồi (Response Inspector):**
  * Nhấn **Send** để backend Rust gửi yêu cầu trực tiếp đến máy chủ đích.
  * Hiển thị kết quả phản hồi theo thời gian thực bao gồm: Mã trạng thái phản hồi (Status Code), Response Headers và nội dung Response Body đầy đủ.

---

## 4. Két Sắt Bảo Mật Mã Hóa (Encrypted Credential Vault)
* **Xác thực phiên an toàn:** Băm mật khẩu sử dụng thuật toán SHA-256 để kiểm tra phiên đăng nhập an toàn cục bộ.
* **Lưu trữ dữ liệu mã hóa:** Sử dụng thuật toán mã hóa đối xứng AES-GCM (256-bit) để mã hóa các thông tin nhạy cảm, mã token bảo mật và lưu trữ an toàn trong tệp cấu hình mã hóa của trình duyệt.
