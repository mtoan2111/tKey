# E10 R6 · Kết quả kiểm thử macOS

[Bàn giao R6](e10-r6.md) · [Lỗi đã biết của 0.3.9](known-issues-0.3.9.md) · [Lịch sử](e10-history.md)

Kiểm thử bản `main` [7be9965](https://github.com/mtoan2111/tKey/commit/7be996547c0cc3b83d57184e2f5032928c586c4c) (đã gộp PR #36 và #37) trên macOS. Mốc đối chiếu là [4001ecc](https://github.com/mtoan2111/tKey/commit/4001eccb932bda76c4d962e74e38eeb920f886ab), bản đang ở trạng thái nháp của 0.3.9. Chưa đóng gói, chưa phát hành, không tạo tag.

**Máy thử:** macOS 15.7.7, Apple M1 Pro, bàn phím vật lý. Cả hai bản dựng cục bộ, chữ ký ad-hoc (`python3 scripts/macos.py`). Nguồn gõ ABC, Telex, Unicode dựng sẵn, gõ tắt tắt tạm khi đo rồi hoàn nguyên. Mỗi lúc chỉ chạy một tKey.

**Phạm vi.** Tài liệu này chỉ có kết quả của máy Mac. Phiên này **không chạy Windows thật**. Số liệu Windows trong [bàn giao R6](e10-r6.md) vẫn là Wine và mô phỏng. Kết quả trên Windows thật nằm ở [kết quả Windows](e10-r6-windows-results.md).

## 1. Kiểm thử tự động (đạt)

| Bước | Kết quả |
|---|---|
| `python3 scripts/test.py` và `--sanitize` | đạt |
| `cargo test --locked` | 46 + 6 + 16 + 33 ca đạt; 2 + 4 ca đánh dấu `ignored` (khớp bàn giao R6) |
| `sh scripts/web-test.sh && ./build/web-test` | đạt, cả bốn kiểu ô (chat, rich, box, line) |
| `sh scripts/preview.sh && ./build/preview` | đạt: phím vật lý (split = false và true), gợi ý tìm kiếm, clipboard không đổi, cài đặt khứ hồi, nhà cung cấp AX chậm |
| `cargo test --locked --release --test bench -- --ignored` | 4/4 đạt |
| `python3 scripts/macos.py` | dựng được tKey 0.3.9 |

Không có `swift test` trong repo. `tests/` không đổi so với 4001ecc, và mô hình AX `vaxng` với khoảng cách n–g 5/15/35/70/150/200 ms nằm ngoài repo, nên số 10/10 trong R6 **chưa được kiểm lại**.

## 2. Gõ thật bằng tay trên bản 7be9965

| Ca | Ứng dụng | Kết quả |
|---|---|---|
| `vaxng` | ô Google, Edge | `vãng`, đạt |
| `vax123456789` | ô Google, Edge | `vã123456789`, đạt |
| `dowwwwwwww` | ô Google, Edge | `dowwwww` (số `w` chưa đếm chính xác); không còn `do` kèm nhiều `ư` |
| `haf` | ô "Ga đi" trang bán vé, Edge | `haf nội`, **vẫn lỗi** (có từ 0.3.8) |
| `usser baos xin chaof banj tieengs vieetj` | ChatGPT | `user báo xin chào bạn tiếng việt`, đạt |
| `awsd`, Backspace nhanh, `s` | ChatGPT | `ăs`; không ra `ắăs` |
| Ô nháp | Telegram | đạt |
| Ô địa chỉ, `vabk` rồi Backspace hai lần và `x` | trình duyệt | đạt |
| Câu có dấu bằng phím vật lý | — | đạt |

## 3. Gõ nhanh `RapidInput` (7be9965)

`tests/RapidInput.swift`, 24 ca mỗi lượt (sáu loại ô × bốn nhịp), ba lượt. Số dấu cách luôn khớp (504/504).

| Khoảng cách phím | Kết quả |
|---|---|
| 12 ms | đạt mọi ca ở cả ba lượt |
| 5 ms | 0 đến 2 ca hỏng mỗi lượt, tuỳ lượt và loại ô |
| 2 ms (khoảng 500 phím/giây, giữ nhiều phím chồng nhau) | hỏng ở mọi loại ô, cả ba lượt |

Mỗi lượt hỏng 7 đến 8 ca trên 24. Từ hỏng thường giữ nguyên chữ thô (`cacs`, `xoas`...). **Không có mốc 4001ecc** cho bài này, vì lúc chạy bản đó chưa có quyền Trợ năng và cả 24 ca ra chữ thô.

## 4. Chrome và Firefox, 7be9965 so với 4001ecc

Phím gửi từ hệ điều hành bằng `CGEvent` (phím giả có mã phím thật và chuỗi Unicode), driver Selenium chỉ đọc lại nội dung ô. Chrome 159 và Firefox 162, hồ sơ tạm. Bốn ô (contenteditable, textarea, input, search), bảy ca, khoảng cách 40/12/5 ms. Mã thử không đưa vào Git.

| | 4001ecc | 7be9965 |
|---|---|---|
| Chrome, tổng 60 ca | 42/60 | 42/60 |
| Firefox, tổng 60 ca | 35/60 | 40/60 |
| Cách 12 ms, cả hai trình duyệt | hỏng 1 ca (Chrome), 2 ca (Firefox) | đạt 20/20 ở cả hai |
| Cách 40 ms, Chrome | 20/20 | 19/20 |

Ở 12 và 40 ms: `vaxng` ra `vãng`, `vax123456789` ra `vã123456789`, `haf nooij` ra `hà nội`, `usser` ra `user`, `awsd` + Backspace + `s` ra `ăs`, `dowwwwwwww` ra `dowwwwwww`. Kết luận: R6 **không tệ hơn** 4001ecc ở các ca này và đạt hơn ở 12 ms.

## 5. Hiện tượng đã gặp và chưa xử lý

Các mục này đều xuất hiện ở **cả hai bản**, nên không phải hồi quy của R6. Chi tiết và cách tái hiện nằm trong [lỗi đã biết](known-issues-0.3.9.md).

1. **Firefox, lần gõ đầu sau khi mở:** ô đầu tiên ra chữ thô cả 5 ca rồi các ô sau đạt. Lặp lại với ô đầu là textarea, input và contenteditable đều như vậy. Chrome không bị. Nguyên nhân chưa biết.
2. **Chrome và Firefox, mất dấu ở từ đầu câu** (`cacs` giữ chữ thô, phần còn lại đúng), thỉnh thoảng.
3. **Ô "Ga đi" Edge:** `haf` giữ chữ thô ở từ đầu. Nguyên nhân chưa biết.
4. **Cách phím ≤ 5 ms** hỏng ở mọi trình duyệt và ô (`úser`, `ăss`, `dowưwwwww`). Đây là tốc độ người thật không đạt, nhưng chưa rõ giới hạn thật.
5. **`baos`, Space, Backspace, `s` ra `báo`:** thuộc quy ước mở lại từ của lõi, giữ nguyên.
6. **`ưs` trong phép thử Backspace nhanh:** chưa phân tích.

## 6. Chưa kiểm tra

- Windows thật (x64, x86, arm64), Raw Input, Game Enter/T/Auto trên Windows và trên macOS.
- VNI, TSF/IMK, TCVN3 và VIQR khi gõ thật, macOS 26, Safari, ô mật khẩu.
- `RapidInput` trên bản 4001ecc để làm mốc.
- Gõ bằng tay trong Chrome và Firefox. Phép thử ở mục 4 dùng phím giả, người gõ thật có thể khác.

## 7. Cách thử lại

Cần quyền Trợ năng cho **chính bản dựng đang thử**. Chữ ký ad-hoc khác nhau giữa các bản dựng, nên mỗi bản dựng phải được cấp quyền lại. Tiến trình gửi phím cũng cần quyền gửi phím. Tắt gõ tắt khi chạy `RapidInput`, và hoàn nguyên sau khi xong.
