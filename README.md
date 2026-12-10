# kripconv

`kripconv` encodes text as EUC-KR bytes and packs those bytes into IPv4 or IPv6
addresses. It can also decode address lists back into text. The addresses are
used as a byte container; this tool does not send network traffic.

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
  For example, `"걸음이 불편한 사람이 범인이다."` becomes an IP code:

```sh
cargo run -- --space "걸음이 불편한 사람이 범인이다."
```

For example, the IPv6 output is:

```text
b0c9:c0bd:c0cc:20ba:d2c6:edc7:d120:bbe7 b6f7:c0cc:20b9:fcc0:cec0:ccb4:d92e:0
```

## Encoding details and limitations

- Text is encoded using `encoding_rs`'s EUC-KR encoding. Characters that
  cannot be represented are replaced by the encoding implementation.
- Encoded bytes are packed in order into address octets. Two-byte characters
  are kept within one address.
- Addresses contain no ordering metadata. Supply them in the same order in
  which they were encoded; the decoder concatenates their octets in input
  order.
- Addresses have fixed widths. Unused octets are zero-filled, and the decoder
  removes trailing zero octets as padding.

This is a simple text-to-bytes demonstration, not an IP networking protocol.

## JavaScript self-check

`misc/decode.ts` exports `decodeAddresses(input)` for TypeScript projects such
as React and Angular. It accepts a whitespace-separated string or an array of
addresses, detects IPv4/IPv6 automatically, and returns the decoded EUC-KR text.
The browser or Node.js runtime must provide `TextDecoder` with `euc-kr` support.

```ts
import { decodeAddresses } from "./misc/decode";

const answer = decodeAddresses(addressInput);
```

For plain JavaScript, `misc/decode.js` also supports Node.js and classic browser
scripts:

Node.js:

```js
const { decodeAddresses } = require("./misc/decode.js");
console.log(decodeAddresses("197.215.189.186 198.174.0.0"));
```

Browser:

```html
<script src="./misc/decode.js"></script>
<script>
  console.log(kripconv.decodeAddresses("197.215.189.186 198.174.0.0"));
</script>
```
