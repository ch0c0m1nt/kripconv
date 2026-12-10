# kripconv

[English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md)

`kripconv` encodes text as EUC-KR by default, or UTF-16LE in Unicode mode, and
packs the encoded bytes into IPv4 or IPv6 addresses. It can also decode
addresses back into text. The addresses are used as a byte container; this
tool does not send network traffic.

Try the [web example](https://ch0c0m1nt.github.io/kripconv-web/).

## Requirements

- Rust (edition 2024)

## Usage

IPv6 is the default format:

```sh
cargo run -- "안녕하세요"
```

Select IPv4 explicitly:

```sh
cargo run -- --ipv4 "테스트"
```

The following format options are supported:

- `v4`, `-4`, `--ipv4`: use IPv4
- `v6`, `-6`, `--ipv6`: use IPv6 (the default)

Encoded addresses are printed one per line by default. Use `-s`, `--sp`, or
`--space` to print them on one space-separated line:

```sh
cargo run -- --ipv4 --space "테스트"
```

Decode a whitespace-separated list of addresses with `-d` or `--decode`:

```sh
cargo run -- --decode --ipv4 "190.200.179.231 199.207.188.188 191.228.0.0"
```

These addresses decode to `안녕하세요`.

Addresses can also be read from a file, one or more per line:

```sh
cargo run -- --decode --ipv6 --file addresses.txt
```

`-f` is an alias for `--file`. When encoding, the text can be supplied as
command-line arguments or read from a file:

```sh
cargo run -- --file message.txt
```

### Self-check quizzes and spoiler prevention

- For self-check quizzes, publish the answer and its explanation together as
  encoded IP addresses. Readers can decode them when they are ready to check
  their answers.
- To prevent spoilers, encode a reveal instead of posting it in plain text.
  The same idea can be shared in different languages:

#### English (UTF-16LE)

```sh
cargo run -- --unicode --space "The person with a limp is the culprit."
```

```text
5400:6800:6500:2000:7000:6500:7200:7300 6f00:6e00:2000:7700:6900:7400:6800:2000 6100:2000:6c00:6900:6d00:7000:2000:6900 7300:2000:7400:6800:6500:2000:6300:7500 6c00:7000:7200:6900:7400:2e00::
```

#### Korean (EUC-KR)

Korean text can use the default EUC-KR encoding; no Unicode switch is needed.

```sh
cargo run -- --space "걸음이 불편한 사람이 범인이다."
```

```text
b0c9:c0bd:c0cc:20ba:d2c6:edc7:d120:bbe7 b6f7:c0cc:20b9:fcc0:cec0:ccb4:d92e:0
```

#### Japanese (UTF-16LE)

```sh
cargo run -- --unicode --space "足を引きずる人物が犯人だ。"
```

```text
b38d:9230:155f:4d30:5a30:8b30:ba4e:6972 4c30:af72:ba4e:6030:230::
```

## Encoding details and limitations

- By default, text is encoded using `encoding_rs`'s EUC-KR encoding.
  Characters that cannot be represented are replaced by the encoding
  implementation.
- Use `-u`, `--global`, or `--unicode` to encode and decode as UTF-16LE
  instead. UTF-16LE supports text in English, Korean, Japanese, and other
  languages without EUC-KR's character limitations. UTF-16LE data is emitted
  without a byte-order mark.
- Encoded bytes are packed in order into address octets. EUC-KR two-byte
  sequences and UTF-16 code units are not split across address boundaries;
  UTF-16 surrogate pairs may span adjacent addresses.
- Addresses contain no ordering metadata. Supply them in the same order in
  which they were encoded; the decoder concatenates their octets in input
  order.
- Addresses have fixed widths. Unused octets are zero-filled, and the decoder
  removes trailing zero octets as padding.

This is a simple text-to-bytes demonstration, not an IP networking protocol.

## JavaScript self-check

`misc/decode.ts` exports `decodeAddresses(input, encoding)` for TypeScript
projects such as React and Angular. It accepts a whitespace-separated string
or an array of addresses, detects IPv4/IPv6 automatically, and defaults to
EUC-KR. Pass `"utf-16le"` when the addresses were generated with the Unicode
switch. The browser or Node.js runtime must provide `TextDecoder` with the
requested encoding support.

```ts
import { decodeAddresses } from "./misc/decode";

const answer = decodeAddresses(addressInput);
const unicodeAnswer = decodeAddresses(addressInput, "utf-16le");
```

For plain JavaScript, `misc/decode.js` also supports Node.js and classic browser
scripts:

Node.js:

```js
const { decodeAddresses } = require("./misc/decode.js");
console.log(decodeAddresses("197.215.189.186 198.174.0.0"));
console.log(
  decodeAddresses("65.0.60.216 13.223.66.0 33.0.0.0", "utf-16le"),
);
```

Browser:

```html
<script src="./misc/decode.js"></script>
<script>
  console.log(kripconv.decodeAddresses("197.215.189.186 198.174.0.0"));
  console.log(
    kripconv.decodeAddresses(
      "65.0.60.216 13.223.66.0 33.0.0.0",
      "utf-16le",
    ),
  );
</script>
```
