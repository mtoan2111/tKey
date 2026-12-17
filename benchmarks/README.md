# Đo tKey

Ba phép đo, theo cách của [Funput/benchmarks](https://github.com/Funput/Funput/tree/main/benchmarks) (MIT). Mã ở [`tests/bench.rs`](../tests/bench.rs), chỉ chạy khi gọi:

```sh
cargo test --release --locked --test bench -- --ignored --nocapture --test-threads=1
```

Mặc định dùng `sample.txt` và `english.txt` trong thư mục này (danh sách nhỏ tự soạn). Muốn đo trên danh sách lớn, tải hai tệp sau vào `.corpus/` (không commit) rồi trỏ biến môi trường tới:

| Tệp | Nguồn | Biến |
|---|---|---|
| `Viet74K.txt` | [duyet/vietnamese-wordlist](https://github.com/duyet/vietnamese-wordlist), GPL-2.0 | `TKEY_CORPUS` |
| `en.tsv` | [Funput, lexicon tiếng Anh](https://github.com/Funput/Funput/tree/main/crates/funput-suggestions/data/lexicon) | `TKEY_ENGLISH` |

Các từ gõ sai được ghi ra `.corpus/missed-*.tsv` và `.corpus/english-*.tsv` (từ, phím đã gõ, kết quả).

## Kết quả

tKey 0.3.5, Windows 10, ngày 17/12/2026. Cột Funput là số **họ công bố**, đo trên máy Apple M, không chạy lại ở đây.

### Tốc độ (Telex, cùng đoạn văn)

| | tKey | Funput engine |
|---|---:|---:|
| Thời gian mỗi phím | ~57 ns | ~110 ns |
| Cấp phát heap mỗi phím | 0 | ~1 |
| `size_of::<Engine>` | 2656 byte | 216 byte |

Hai máy khác nhau nên tốc độ chỉ để tham khảo. Số này không gồm hook bàn phím của hệ điều hành và phần ứng dụng vẽ chữ.

### Gõ lại âm tiết tiếng Việt (Viet74K)

Mỗi âm tiết được đổi ra phím rồi gõ lại. Đúng một trong hai kiểu đặt dấu (`hòa`, `hoà`) là tính đúng.

| Tập | Số âm tiết | Dấu ngay sau nguyên âm | Dấu ở cuối |
|---|---:|---:|---:|
| Âm tiết chuẩn, Telex và VNI | 8.922 | 99,75% | 99,67% |
| Mọi từ không chứa f, j, w, z, Telex | 10.042 | 95,25% | 94,96% |
| Funput công bố, Telex | 8.974 | 99,99% | không đo |

Bộ lọc "âm tiết chuẩn" viết riêng theo bảng âm đầu và vần nên không trùng khít bộ lọc của Funput. Tập không lọc có cả từ ngoại lai và viết tắt.

Những chỗ tKey chưa gõ được (cài đặt mặc định):

- `k` đứng trước `a, o, ô, ơ, u` không nhận dấu: `Kạn` (Bắc Kạn), `Kôn`, `Kốc`.
- Vần `oo` có dấu hoặc có âm cuối đi kèm dấu: `boóc`, `moóc`, `soóc`, `voọc`, `toòng`.
- Gõ dấu ở cuối: `loáo`, `ngoáo`, `quých`, `quýu`.
- Tên địa danh ngoài bảng vần chuẩn (không tính trong tập trên): `Đắk`, `Lắk` chỉ đúng khi gõ dấu ngay sau `ă` (`Ddawsk`), gõ `Ddawks` ra `Đăks`.

### Từ tiếng Anh gõ bằng Telex (25.979 từ, mỗi từ kèm dấu cách)

| Cấu hình | Từ bị sai | Tỷ lệ |
|---|---:|---:|
| tKey, "Tự khôi phục" tắt (**mặc định**) | 7.684 | 29,58% |
| tKey, "Tự khôi phục" bật | 696 | 2,68% |
| Funput, khôi phục khi hết từ | 1.157 | 4,45% |
| Funput, khôi phục ngay khi đang gõ | 509 | 1,96% |

Số của Funput lấy từ `results/english-coverage.txt` của họ.
