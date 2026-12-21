# E10 R7 · Kết quả kiểm thử Windows

[Bàn giao R7](e10-r7.md) · [Windows R6](e10-r6-windows-results.md) · [macOS R7](e10-r7-macos-results.md) · [Lỗi đã biết của 0.3.9](known-issues-0.3.9.md) · [Lịch sử](e10-history.md)

Kiểm thử `main` [11f8eeb](https://github.com/mtoan2111/tKey/commit/11f8eeb) (đã gộp R7 [72653f4](https://github.com/mtoan2111/tKey/commit/72653f487f65206d0f4a89896539d44b80737c04)) trên Windows thật. Đối chiếu hai bản: `7be9965` (R6 kèm lấy mẫu Raw Input, PR #37) và [4001ecc](https://github.com/mtoan2111/tKey/commit/4001eccb932bda76c4d962e74e38eeb920f886ab) (bản nháp của 0.3.9). Chưa đóng gói, chưa phát hành, không tạo tag.

**Máy thử:** Windows 10 Pro 19045, Core i9-12900K, 128 GB RAM, ba màn hình. Dựng bằng `python scripts/windows.py` (MSVC), x64. exe R7 có SHA-256 `E555ABA5F8AB7A18F2781B1DB4609B8825614B2B0202DF639A2442269A14DB16`. Telex, Unicode, tiếng Việt bật, gõ tắt tắt tạm khi thử rồi hoàn nguyên; registry được so sánh giống hệt bản sao lưu sau khi xong. Mỗi lúc chỉ chạy một tKey. Mã thử (công cụ gửi phím, ô Edit giả, bản thử gỡ hook, đo CPU) **không đưa vào Git**.

**Cách gửi phím.** `SendInput` với mã phím ảo, đi qua hook như phím thật. Chuỗi Unicode bị tKey bỏ qua nên không dùng. Với Game Mode, phím giả bị bỏ qua theo thiết kế, nên chỉ phím vật lý mới thử được.

## Hiện trạng (tóm tắt)

**Đã xác nhận trên Windows thật:**

- R7 gắn lại hook bàn phím khi hook chuột còn chạy ở 4/4 mốc nhấn, đều sau khoảng 15 giây; bản 7be9965 chỉ 1/4. Không báo nhầm ở ba đối chứng. Hook bị gỡ bằng bản thử riêng, chưa phải Windows tự tháo.
- Chi phí CPU mỗi phím của R7 ngang 4001ecc; bộ nhớ không tăng khi gõ; kiểm thử tự động, bench và `live_release` đạt.
- Gõ vào Notepad ở 3, 10 và 40 ms đạt các ca chuẩn (`vaxng`, `vax123456789`, `chào bạn việt`, `đường`...), không hồi quy so với R6 và 4001ecc.
- Với ô Edit báo con trỏ cũ, R7 sửa được `dduwowngf` và `awsd`, BS, `s` mà R6 và 4001ecc hỏng.

**Còn lỗi hoặc hạn chế (chi tiết ở mục 7, và mục 11 đến 13 của [lỗi đã biết](known-issues-0.3.9.md)):**

- Sau khi mất hook bàn phím, chữ có dấu ra thô tối đa khoảng 15 giây và không được phát lại.
- Ô Edit chậm từ 50 ms trả chữ thô ở cả ba bản; câu dài khi con trỏ báo cũ mỗi phím vẫn hỏng ở các từ sau.
- Gõ dồn 0 ms rơi về chữ thô; `dowwwwwwww` ra `dowưwưwưw` ở 0 ms. Có từ trước R6.
- Độ trễ p50 cao hơn khoảng 0,4 ms trong một lượt đo, chưa lặp lại.

**Chưa kiểm tra, không được tính là đạt (mục 8):** Game Mode với phím vật lý ở R7, Telegram, Chrome, Edge, Firefox, ô địa chỉ và ô "Ga đi" trên Windows, Windows tự tháo hook thật, khóa máy và nghỉ rồi thức dậy, DPI trên 100%, AnyDesk, gói x86 và arm64.

**Kết luận.** Không thấy hồi quy so với R6 và 4001ecc ở các ca đã thử. Chưa đủ cơ sở để nói đã hết lỗi trên Windows: các mục chưa kiểm tra ở trên cần người thử bằng phím vật lý trong game và trình duyệt.

## 1. Dựng và kiểm thử tự động (đạt)

| Bước | Kết quả |
|---|---|
| `cargo test --locked` | 49 + 6 + 16 + 33 = 104 ca đạt; 2 + 4 ca `ignored` |
| `cargo test --release --test bench -- --ignored` | 4/4 đạt |
| `cargo test --locked --lib live_release -- --ignored --nocapture` | đạt: chữ ký Ed25519 và kích thước của 4 gói 0.3.8 (macOS, Windows x64, x86, arm64) khớp; không đổi thiết lập TLS |

## 2. Mất riêng hook bàn phím (R7.1)

Chưa có cách khiến Windows tự tháo hook, và đóng băng tiến trình tKey không làm Windows gỡ hook. Vì vậy tôi dựng một bản **chỉ để thử** (không đưa lên Git): khi có tệp cờ, vòng lặp cửa sổ gọi `UnhookWindowsHookEx` cho **hook bàn phím** và giữ nguyên hook chuột, rồi ghi giờ vào log mỗi lần gỡ, yêu cầu gắn lại và gắn xong. Chuột giả di chuyển mỗi 150 ms suốt lúc thử. Phím `a` giữ 80 ms được nhấn ở các mốc +100, +470, +1.300 và +4.970 ms tính từ nhịp watchdog làm mất hook, lặp lại mỗi 5 giây. Sau khi tKey gắn lại hook, gõ `as` vào Notepad và mong ra `á`.

| Mốc nhấn (ms sau nhịp mất hook) | 7be9965 (R6 lấy mẫu) | R7 (11f8eeb) |
|---:|---|---|
| +100 | gắn lại sau 10 s, `as` ra `á` | gắn lại sau 15 s, `as` ra `á` |
| +470 | **không bao giờ gắn lại** (40 s, 9 lần nhấn) | gắn lại sau 15 s, `as` ra `á` |
| +1.300 | **không bao giờ gắn lại** (41 s) | gắn lại sau 15 s, `as` ra `á` |
| +4.970 | **không bao giờ gắn lại** (40 s) | gắn lại sau 15 s, `as` ra `á` |

R7 gắn lại hook trong 4/4 mốc, đều ở nhịp thứ ba (khoảng 15 giây). Trong 15 giây đó các phím bị lọt hook vẫn ra chữ thô, và không được phát lại; đây đúng như mô tả trong [bàn giao R7](e10-r7.md). Bản 7be9965 chỉ phát hiện khi phím rơi vào khung 500 ms của lần lấy mẫu, khớp với phân tích của R7.

**Đối chứng báo nhầm** (R7, hook khỏe, 45 giây mỗi ca, chuột di chuyển liên tục): chỉ di chuột không phím, 0 lần gắn lại; 9 phím thưa (1 phím mỗi 5 giây), 0 lần; gõ liên tục 354 phím, 0 lần.

Giới hạn của phép thử: hook bị gỡ bằng mã thử, không phải do Windows tự tháo. Chưa thử khóa/mở máy, máy nghỉ rồi thức dậy, và trường hợp Windows từ chối đăng ký.

## 3. Gõ vào Notepad (SendInput, mỗi ca 8 lượt, cách phím 0/3/10/40 ms)

| Ca | 3, 10, 40 ms | 0 ms |
|---|---|---|
| `as ees vax chaof banj vieetj` | đạt 8/8 | 8/8 |
| `vaxng`, `vax123456789`, `vabk` + BS + BS + `x` | đạt 8/8 | 8/8 |
| `tieengs vieetj nguwowfi hocj sinh` | đạt 8/8 | **0/8** (từ `học` ra `hocj`) |
| `Vieetj Nam` | đạt 8/8 | 2/8 |
| `dduwowngf` | 3 ms: 7/8 lần đầu (một lần ra `đươngf`), 10 và 40 ms 8/8 | 8/8 |
| `awsd`, BS, `s` | `ăs` | `ăs` |
| `baos`, Space, BS, `s` | `báo` | `báo` |
| `dowwwwwwww` | `dowwwwwww` | `dowưwưwưw` |

Ca 0 ms hỏng giống R6 và 4001ecc, không phải hồi quy. Lần `đươngf` ở 3 ms không lặp lại khi chạy 40 lượt mỗi bản (R7, 7be9965 và 4001ecc, hai vòng): cả ba đạt 40/40 cho `dduwowngf`, câu `as ees vax…` và `tieengs vieetj…`.

Độ trễ `s` sau `a` đến khi ra `á` (300 lần, đã gồm thời gian đọc lại): R7 p50 6,10 / p95 7,51 / p99 11,81 / max 15,08 ms. R6 trước đó p50 5,71 / p95 6,97 / p99 9,97 / max 16,35; 4001ecc p50 5,72 / p95 6,55 / p99 9,40 / max 12,66. R7 chậm hơn khoảng 0,4 ms ở p50. Mỗi bản chỉ đo một lượt và không lặp lại, nên chưa kết luận đây là khác biệt thật.

## 4. Ô Edit chậm hoặc báo con trỏ cũ (R7.5)

Ứng dụng Win32 tự viết có ô `EDIT` thật (nhiều dòng). Hai chế độ: chờ N ms trước khi xử lý mỗi ký tự, và trả con trỏ **cũ** ở lần `EM_GETSEL` đầu tiên sau mỗi ký tự (mô phỏng điều R7 xử lý ở `typing_selection`). Ba bản, 10 ms giữa các phím.

| Chế độ | Ca | R7 | 7be9965 | 4001ecc |
|---|---|---|---|---|
| con trỏ cũ mỗi phím | `dduwowngf` | **6/6 `đường`** | 0/6 (`ddưoừng`) | 0/6 (`ddưoừng`) |
| con trỏ cũ mỗi phím | `awsd`, BS, `s` | `ăs` 6/6 | `aứs` 6/6 | `aứs` 6/6 |
| con trỏ cũ mỗi phím | `vaxng`, `vax123456789`, `vabk`+BS+BS+`x` | 6/6 | 6/6 | 6/6 |
| con trỏ cũ mỗi phím | câu `as ees vax chaof banj vieetj` | **0/6** (`á ês vã chào banj vieetj`) | 0/6 (`as ês vã chào banj vieetj`) | 0/6 |
| chờ 50 ms mỗi ký tự | mọi ca (3 lượt) | chữ thô | chữ thô | chữ thô |
| chờ 200 ms | `vaxng`, `vax123456789`, `vabk` (2 lượt) | chữ thô | chữ thô | chữ thô |
| chờ 2000 ms | `vaxng` (2 lượt) | chữ thô | chữ thô | chữ thô |

Kết luận: với con trỏ cũ, R7 sửa được `dduwowngf` và `awsd`+BS+`s` mà R6 và 4001ecc hỏng. Khi ô chậm từ 50 ms trở lên (tôi chặn cả luồng giao diện của ô), cả ba bản đều trả chữ thô. Đó là đường lùi an toàn (không sửa nhầm), nhưng người dùng sẽ không có dấu. Ô giả này khác ô chậm thật vì chặn toàn bộ luồng, nên chưa suy ra được hành vi trong ứng dụng thật. Câu dài trong chế độ con trỏ cũ vẫn hỏng ở các từ sau ở cả ba bản.

## 5. Hiệu năng

| Đo (12 giây gõ mỗi lượt, 5 lượt xen kẽ) | 4001ecc | 7be9965 | R7 |
|---|---|---|---|
| nghìn chu kỳ CPU mỗi phím (trung vị) | 1372 | 1401 | **1361** |
| ms CPU mỗi phím (khoảng) | 0,22–0,30 | 0,24–0,40 | 0,19–0,38 |

R7 ngang 4001ecc ở chi phí mỗi phím. Vùng làm việc 33,7 MB. Bộ nhớ không tăng khi gõ (33,7 đến 33,8 MB, riêng 13,3 MB, 302 handle không đổi).

CPU khi rảnh (60 giây, tổng chu kỳ tiến trình): 4001ecc 26,6 triệu, 7be9965 7,1 triệu, R7 2,2 triệu, tức dưới 0,015% một nhân ở cả ba. Phần lớn số của 4001ecc có thể đến từ lúc khởi động trong 5 giây đầu, nên chưa kết luận R7 rẻ hơn.

Không đo: số `WM_INPUT` thật, độ trễ trong lúc chơi game, thời gian vẽ.

## 6. Giao diện, Notepad và Game Mode

- Trang Ứng dụng của bản này đúng thiết kế (một nhãn chế độ kèm menu), đã xác nhận ở lượt trước.
- **Game Mode: chưa thử lại ở R7.** League of Legends không chạy lúc thử. Kết quả của lượt trước (7be9965, phím vật lý, Game Enter) nằm ở [kết quả R6](e10-r6-windows-results.md); R7 đổi đường nhận phím và ô Edit nên cần thử lại bằng phím vật lý.

## 7. Hiện tượng còn gặp

1. **Mất hook bàn phím:** R7 chỉ gắn lại ở nhịp thứ ba (khoảng 15 giây). Trong lúc đó mọi chữ có dấu ra thô.
2. **Gõ dồn 0 ms** rơi về chữ thô trong Notepad (`học` thành `hocj`, `Vieetj Nam` thô 6/8), `dowwwwwwww` ra `dowưwưwưw`. Có cả ở R6 và 4001ecc.
3. **`dduwowngf` ở 3 ms** ra `đươngf` một lần trong 8 lượt đầu, không lặp lại trong 240 lượt sau.
4. **Ô chậm từ 50 ms:** cả ba bản trả chữ thô.
5. **Câu dài khi ô báo con trỏ cũ mỗi phím:** các từ sau từ thứ ba vẫn thô ở cả ba bản.
6. Độ trễ p50 của R7 cao hơn khoảng 0,4 ms trong một lượt đo, chưa lặp lại.

## 8. Chưa kiểm tra

- Game Mode với phím vật lý ở R7 (Enter, Esc, Alt+Tab, giữ W), Game Auto và Game T, mốc G1–G7.
- Telegram, Chrome, Edge, Firefox, ô địa chỉ và ô "Ga đi" trên Windows (công cụ điều khiển máy chỉ cho đọc trình duyệt, và tôi không gõ vào Telegram của bạn trong lượt này).
- Windows tự tháo hook thật; khóa/mở máy; máy nghỉ rồi thức dậy; DPI trên 100%; AnyDesk.
- Hàng đợi phím hoãn trên ô chậm thật; ô có vùng chọn, hai ô trùng chữ, ô mật khẩu (kiểm tra điều kiện kết luận của R7).
- Gói x86 và arm64; gói dựng bằng Zig từ `main`.
