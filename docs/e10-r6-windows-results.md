# E10 R6 · Kết quả kiểm thử Windows

[Bàn giao R6](e10-r6.md) · [Kết quả macOS](e10-r6-macos-results.md) · [Lỗi đã biết của 0.3.9](known-issues-0.3.9.md) · [Lịch sử](e10-history.md)

Kiểm thử bản R6 [6a64592](https://github.com/mtoan2111/tKey/commit/6a64592) trên Windows thật, rồi bản vá [PR #37](https://github.com/mtoan2111/tKey/pull/37) (lấy mẫu Raw Input) tại `main` [7be9965](https://github.com/mtoan2111/tKey/commit/7be9965). Mốc đối chiếu là [4001ecc](https://github.com/mtoan2111/tKey/commit/4001eccb932bda76c4d962e74e38eeb920f886ab), bản đang ở trạng thái nháp của 0.3.9. Chưa đóng gói, chưa phát hành, không tạo tag.

**Máy thử:** Windows 10 Pro 19045, Core i9-12900K, 128 GB RAM, ba màn hình. Dựng bằng `python scripts/windows.py` (MSVC). Telex, Unicode, tiếng Việt bật, gõ tắt tắt tạm khi đo rồi hoàn nguyên. Registry của người dùng được sao lưu trước và so sánh giống hệt sau mỗi lượt thử. Mã thử (công cụ gửi phím, ứng dụng game giả, đo CPU) **không đưa vào Git**.

**Cách gửi phím.** Phần lớn ca tự động dùng `SendInput` với mã phím ảo (đi qua hook của tKey như phím thật). Chuỗi Unicode (clipboard hoặc `VK_PACKET`) luôn bị tKey bỏ qua nên không thử được kiểu gõ. Riêng Game Mode: **mọi phím giả bị bỏ qua khi Game Mode bật** (`ignored_synthetic`), nên chỉ phím vật lý mới thử được.

## 1. Dựng và kiểm thử tự động (đạt)

| Bước | Kết quả |
|---|---|
| `cargo test --locked` trên 6a64592 | 44 + 6 + 16 + 33 = 99 ca đạt; 2 + 4 ca `ignored` |
| `cargo test --locked` trên 7be9965 | 49 + 6 + 16 + 33 = 104 ca đạt (thêm 5 ca của `Sampled`); 2 + 4 ca `ignored` |
| `cargo test --release --test bench -- --ignored` | 4/4 đạt: Telex 64 ns/phím, VNI 63 ns/phím, 0 cấp phát, Engine 2704 byte |
| `packaged_executable` (ignored) | đạt |

Ghi chú: [bàn giao R6](e10-r6.md) ghi 96 ca Rust. Trên Windows đếm được 99 (6a64592) và 104 (7be9965).

## 2. Gõ vào Notepad bằng `SendInput` (mỗi ca 10 lượt, cách phím 3/10/40 ms)

| Ca | Kết quả |
|---|---|
| `as ees vax chaof banj vieetj` | đạt 10/10 |
| `vaxng` | `vãng`, đạt 10/10 |
| `vax123456789` | `vã123456789`, đạt 10/10 |
| câu dài, `dduwowngf`, `Vieetj Nam` | đạt 10/10 |
| `vabk`, Backspace, Backspace, `x` | đạt 10/10 |
| `awsd`, Backspace, `s` | `ăs` (không ra `ắăs`) |
| `baos`, Space, Backspace, `s` | `báo` (quy ước mở lại từ của lõi) |
| `dowwwwwwww` | `dowwwwwww` |
| cách phím 0 ms (dồn một loạt) | **rơi về chữ thô**; 4001ecc cho kết quả y hệt, nên không phải hồi quy |

Độ trễ của `s` sau `a` đến khi ra `á`:

| | p50 | p95 | p99 | lớn nhất |
|---|---|---|---|---|
| R6 | 5,71 ms | 6,97 ms | 9,97 ms | 16,35 ms |
| 4001ecc | 5,72 ms | 6,55 ms | 9,40 ms | 12,66 ms |

## 3. Ô nhập chậm, mất hook, Telegram

- **Ô nhập chậm** (Tk Entry có độ trễ 0/50/200 ms): R6 và 4001ecc đạt như nhau. Ô thử này **không chạm** hàng đợi phím hoãn của R6, nên đường đó chưa được thử trên ô chậm thật.
- **Mất hook:** đóng băng tiến trình tKey bằng `NtSuspendProcess` không làm Windows gỡ hook, tKey hồi phục sau 0,7 giây. Đây **không phải** tình huống mất hook thật. Mất hook bàn phím khi chuột còn chạy chưa mô phỏng được; logic chỉ có kiểm thử đơn vị.
- **Telegram** (ô nháp của Saved Messages, không gửi): đạt, kiểm bằng đọc lại clipboard (`bạn bạn bạn bạn vãng học`), vì ảnh chụp bị đường gạch đỏ chính tả che dấu nặng.

## 4. Hiệu năng

| Đo | Kết quả |
|---|---|
| Bộ nhớ khi rảnh | 0% CPU; vùng làm việc 31–34 MB (riêng khoảng 13 MB) |
| Gõ 2365 phím | không tăng bộ nhớ, không rò handle |
| CPU mỗi phím, R6 (6a64592) | 0,50–0,58 ms |
| CPU mỗi phím, 4001ecc | 0,19–0,41 ms |
| CPU mỗi phím, R6 bỏ Raw Input | 0,24–0,38 ms |

Nguyên nhân chênh lệch là `WM_INPUT` cho mỗi lần nhấn và nhả phím (khoảng 0,14 ms mỗi thông báo, cùng luồng với hook). [PR #37](https://github.com/mtoan2111/tKey/pull/37) chuyển sang nghe Raw Input 500 ms mỗi nhịp 5 giây. Đo lại bằng chu kỳ CPU (12 giây gõ mỗi lượt, 6 lượt), nghìn chu kỳ mỗi phím:

| 4001ecc | R6 | R6 bỏ Raw Input | main 7be9965 |
|---|---|---|---|
| 1577 | 1703 | 1571 | **1579** |

Một bản tạm có ghi log cho thấy mẫu chạy đúng nhịp: khi rảnh `typed=0 seen=0`, khi gõ `typed` 64–72 và `seen` 74–82. Các lần đo sau vá đều làm lúc League of Legends đang chạy nền; **chưa đo CPU lúc máy rảnh sau vá**.

## 5. Game Mode trong League of Legends (phòng tập, phím vật lý, Game Enter)

Bản 7be9965 chạy một mình, bật `game.log`. Người thử gõ phím thật, tôi đọc log.

- Nhận game đúng: `focus enters league of legends.exe mode=2`.
- Phím điều khiển đi thẳng vào game khi chat đóng (có lượt log "70 letter or digit presses went to the game untouched").
- Enter mở chat (`ime_mode=1`, `chat_after=true`), Esc hoặc Enter đóng chat; mọi lần kiểm tra IME khớp trạng thái tKey tin (`trusted=true`).
- Alt+Tab khi chat đang mở: sau khoảng 200 ms log ghi `chat state corrected: game says open=true`, tKey đồng bộ lại.
- Người thử xác nhận bằng mắt: chữ Việt trong khung chat đúng và phím W có tác dụng ngay sau khi đóng chat.

Game giả (hai ứng dụng Win32 tự viết) với phím giả ra chữ thô ở mọi trạng thái. Đó là do `ignored_synthetic`, không phải lỗi.

## 6. Giao diện

Trang Ứng dụng của `main` hiện mỗi dòng một nhãn chế độ kèm menu hai nhóm (commit 8994cef). Người thử xác nhận đúng. Lưu ý vận hành: bản v2 cũ vẫn có dải 6 nút, dễ nhầm khi chạy lại nhầm bản.

## 7. Hiện tượng còn gặp và lỗi chưa xử lý

1. **Gõ dồn 0 ms rơi về chữ thô** trong Notepad. Có cả ở 4001ecc. Mức ưu tiên thấp vì người thật không đạt tốc độ này.
2. **`dowwwwwwww` ra `dowwwwwww`**: giữ chữ `w` thừa; số lần lặp chưa đối chiếu với quy ước Telex.
3. **`baos`, Space, Backspace, `s` ra `báo`**: quy ước mở lại từ của lõi, giữ nguyên.
4. **CPU mỗi phím** của R6 gốc gấp đôi 4001ecc. Đã giải bằng PR #37; số đo lúc rảnh sau vá chưa làm.
5. **Chrome, Edge, Firefox trên Windows chưa gõ thử.** Các trình duyệt chỉ được phép đọc trong công cụ điều khiển máy, nên các mục "ô địa chỉ" và "Ga đi" ở [lỗi đã biết](known-issues-0.3.9.md) chưa có kết quả Windows.

## 8. Chưa kiểm tra

- Mất hook bàn phím thật khi chuột còn chạy; máy nghỉ và thức dậy; màn hình DPI trên 100%.
- Hàng đợi phím hoãn của R6 trên ô chậm thật (Tk Entry không chạm đến nó).
- Game Auto và Game T trong game thật; Esc rồi W theo mốc thời gian G1–G7 chưa đo; game khác ngoài League of Legends; ô chat gửi đi thật (tin nhắn trong game không được gửi).
- AnyDesk hoặc điều khiển từ xa trong lượt thử này; TSF; VNI, TCVN3, VIQR khi gõ thật.
- Gói Windows x86 và arm64; gói dựng lại từ `main` (bản nháp 0.3.9 dựng từ 4001ecc).
