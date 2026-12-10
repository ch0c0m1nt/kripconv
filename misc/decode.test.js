const test = require("node:test");
const assert = require("node:assert/strict");
const { decodeAddresses } = require("./decode.js");

test("decodes space-separated IPv4 addresses and removes padding", () => {
  assert.equal(decodeAddresses("197.215.189.186 198.174.0.0"), "테스트");
});

test("decodes IPv6 addresses and removes padding", () => {
  assert.equal(
    decodeAddresses("c5d7:bdba:c6ae::"),
    "테스트",
  );
});

test("rejects mixed IP versions", () => {
  assert.throws(() => decodeAddresses(["127.0.0.1", "::1"]), /single IP version/);
});
