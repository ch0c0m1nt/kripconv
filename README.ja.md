# kripconv

[English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md)

`kripconv` は、デフォルトでテキストを EUC-KR に、Unicode モードでは UTF-16LE にエンコードし、IPv4 または IPv6 アドレスに格納します。アドレスの一覧をテキストにデコードすることもできます。アドレスはバイトコンテナとして使用され、このツールはネットワーク通信を行いません。

ウェブ版の例は[こちら](https://ch0c0m1nt.github.io/kripconv-web/)から利用できます。

## 必要条件

- Rust（エディション 2024）

## 使い方

デフォルトのアドレス形式は IPv6 です。

```sh
cargo run -- "안녕하세요"
```

IPv4 を指定するには、次のように実行します。

```sh
cargo run -- --ipv4 "테스트"
```

対応しているアドレス形式のオプション:

- `v4`、`-4`、`--ipv4`: IPv4 を使用
- `v6`、`-6`、`--ipv6`: IPv6 を使用（デフォルト）

エンコードしたアドレスは、デフォルトでは1行に1つずつ出力されます。
`-s`、`--sp`、または `--space` を指定すると、スペース区切りで1行に
出力されます。

```sh
cargo run -- --ipv4 --space "테스트"
```

`-d` または `--decode` を指定すると、スペース区切りのアドレス一覧を
デコードできます。

```sh
cargo run -- --decode --ipv4 "190.200.179.231 199.207.188.188 191.228.0.0"
```

このアドレスは `안녕하세요` にデコードされます。

アドレスをファイルから読み込むこともできます。ファイルには1行または
複数行でアドレスを記述できます。

```sh
cargo run -- --decode --ipv6 --file addresses.txt
```

`-f` は `--file` の別名です。エンコードするテキストはコマンドライン引数で
指定するか、ファイルから読み込めます。

```sh
cargo run -- --file message.txt
```

### セルフチェッククイズとネタバレ防止

- セルフチェッククイズの答えと解説をIPアドレスにエンコードして一緒に
  公開すると、読者は答え合わせをしたいときにデコードできます。
- ネタバレを平文で投稿する代わりに、内容をエンコードして公開できます。
  同じ内容を複数の言語で表現できます。

#### 英語（UTF-16LE）

```sh
cargo run -- --unicode --space "The person with a limp is the culprit."
```

```text
5400:6800:6500:2000:7000:6500:7200:7300 6f00:6e00:2000:7700:6900:7400:6800:2000 6100:2000:6c00:6900:6d00:7000:2000:6900 7300:2000:7400:6800:6500:2000:6300:7500 6c00:7000:7200:6900:7400:2e00::
```

#### 韓国語（EUC-KR）

韓国語のテキストにはデフォルトの EUC-KR エンコーディングを使用できるため、
Unicode オプションは不要です。

```sh
cargo run -- --space "걸음이 불편한 사람이 범인이다."
```

```text
b0c9:c0bd:c0cc:20ba:d2c6:edc7:d120:bbe7 b6f7:c0cc:20b9:fcc0:cec0:ccb4:d92e:0
```

#### 日本語（UTF-16LE）

```sh
cargo run -- --unicode --space "足を引きずる人物が犯人だ。"
```

```text
b38d:9230:155f:4d30:5a30:8b30:ba4e:6972 4c30:af72:ba4e:6030:230::
```

## エンコードの詳細と制限

- デフォルトでは、テキストは `encoding_rs` の EUC-KR エンコーディングで
  変換されます。EUC-KR で表現できない文字は、エンコード処理によって
  代替文字に置き換えられます。
- `-u`、`--global`、または `--unicode` を指定すると、UTF-16LE で
  エンコードおよびデコードします。UTF-16LE は EUC-KR の文字制限がなく、
  英語、韓国語、日本語などのテキストに対応します。UTF-16LE データには
  バイト順マーク（BOM）は含まれません。
- エンコードされたバイトは順番にアドレスのオクテットへ格納されます。
  EUC-KR の2バイトシーケンスと UTF-16 のコード単位はアドレス境界で
  分割されません。UTF-16 のサロゲートペアは隣接するアドレスにまたがる
  場合があります。
- アドレスには順序情報が含まれません。エンコード時と同じ順序で
  アドレスを指定してください。デコーダーは入力順に各アドレスの
  オクテットを連結します。
- アドレスの長さは固定です。未使用のオクテットは0で埋められ、
  デコーダーは末尾の0パディングを削除します。

このツールはテキストとバイトを変換する簡単なデモであり、IPネットワーク
プロトコルではありません。

## JavaScript セルフチェック

`misc/decode.ts` は、React や Angular などの TypeScript プロジェクトで
使用できる `decodeAddresses(input, encoding)` をエクスポートします。
スペース区切りの文字列またはアドレス配列を受け取り、IPv4/IPv6 を
自動判別します。デフォルトのエンコーディングは EUC-KR です。Unicode
オプションで生成したアドレスをデコードする場合は、2番目の引数に
`"utf-16le"` を指定してください。ブラウザーまたは Node.js のランタイムが
指定したエンコーディングに対応する `TextDecoder` を提供している必要が
あります。

```ts
import { decodeAddresses } from "./misc/decode";

const answer = decodeAddresses(addressInput);
const unicodeAnswer = decodeAddresses(addressInput, "utf-16le");
```

通常の JavaScript では、Node.js およびブラウザーのクラシックスクリプトで
`misc/decode.js` を使用できます。

Node.js:

```js
const { decodeAddresses } = require("./misc/decode.js");
console.log(decodeAddresses("197.215.189.186 198.174.0.0"));
console.log(
  decodeAddresses("65.0.60.216 13.223.66.0 33.0.0.0", "utf-16le"),
);
```

ブラウザー:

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
