# Unit aliases

The parser accepts integer values followed by one of these labels. Matching is case-insensitive and spaces before the unit are ignored.

| Unit | Multiplier | Aliases |
| --- | ---: | --- |
| B | 1 | b, byte, bytes |
| KB | 1000 | kb, kilobyte, kilobytes |
| MB | 1000000 | mb, megabyte, megabytes |
| GB | 1000000000 | gb, gigabyte, gigabytes |
| TB | 1000000000000 | tb, terabyte, terabytes |
| KiB | 1024 | kib, kibibyte, kibibytes |
| MiB | 1048576 | mib, mebibyte, mebibytes |
| GiB | 1073741824 | gib, gibibyte, gibibytes |
| TiB | 1099511627776 | tib, tebibyte, tebibytes |

Binary units are the right choice when the source data already uses powers of 1024, such as many DNS tooling exports.
