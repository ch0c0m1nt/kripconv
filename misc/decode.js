(function (root, factory) {
  const api = factory();
  if (typeof module === "object" && module.exports) {
    module.exports = api;
  } else {
    root.kripconv = api;
  }
})(globalThis, function () {
  "use strict";

  function parseIPv4(address) {
    const parts = address.split(".");
    if (parts.length !== 4) {
      throw new Error(`Invalid IPv4 address: ${address}`);
    }

    return parts.map((part) => {
      if (!/^\d{1,3}$/.test(part)) {
        throw new Error(`Invalid IPv4 address: ${address}`);
      }
      const octet = Number(part);
      if (octet > 255) {
        throw new Error(`Invalid IPv4 address: ${address}`);
      }
      return octet;
    });
  }

  function parseIPv6(address) {
    let normalized = address.toLowerCase();
    const embeddedIPv4 = normalized.match(/(?:^|:)(\d+\.\d+\.\d+\.\d+)$/);
    if (embeddedIPv4) {
      const octets = parseIPv4(embeddedIPv4[1]);
      const groups = [
        ((octets[0] << 8) | octets[1]).toString(16),
        ((octets[2] << 8) | octets[3]).toString(16),
      ];
      normalized = normalized.slice(0, -embeddedIPv4[1].length) + groups.join(":");
    } else if (normalized.includes(".")) {
      throw new Error(`Invalid IPv6 address: ${address}`);
    }

    const compression = normalized.indexOf("::");
    if (compression !== -1 && compression !== normalized.lastIndexOf("::")) {
      throw new Error(`Invalid IPv6 address: ${address}`);
    }

    let groups;
    if (compression === -1) {
      groups = normalized.split(":");
      if (groups.length !== 8) {
        throw new Error(`Invalid IPv6 address: ${address}`);
      }
    } else {
      const left = normalized.slice(0, compression);
      const right = normalized.slice(compression + 2);
      const leftGroups = left ? left.split(":") : [];
      const rightGroups = right ? right.split(":") : [];
      const missing = 8 - leftGroups.length - rightGroups.length;
      if (missing < 1) {
        throw new Error(`Invalid IPv6 address: ${address}`);
      }
      groups = leftGroups.concat(Array(missing).fill("0"), rightGroups);
    }

    if (
      groups.length !== 8 ||
      groups.some((group) => !/^[\da-f]{1,4}$/.test(group))
    ) {
      throw new Error(`Invalid IPv6 address: ${address}`);
    }

    return groups.flatMap((group) => {
      const value = Number.parseInt(group, 16);
      return [value >> 8, value & 0xff];
    });
  }

  function decodeAddresses(input, encoding) {
    const selectedEncoding = encoding === undefined ? "euc-kr" : encoding;
    if (selectedEncoding !== "euc-kr" && selectedEncoding !== "utf-16le") {
      throw new TypeError("Encoding must be 'euc-kr' or 'utf-16le'");
    }

    const addresses = Array.isArray(input)
      ? input
      : typeof input === "string"
        ? input.trim().split(/\s+/).filter(Boolean)
        : null;

    if (!addresses || addresses.length === 0) {
      throw new TypeError("Expected a non-empty string or array of IP addresses");
    }
    if (addresses.some((address) => typeof address !== "string")) {
      throw new TypeError("Every address must be a string");
    }

    const isIPv6 = addresses[0].includes(":");
    const bytes = [];
    for (const address of addresses) {
      if (address.includes(":") !== isIPv6) {
        throw new Error("Provide addresses of a single IP version");
      }
      bytes.push(...(isIPv6 ? parseIPv6(address) : parseIPv4(address)));
    }

    if (selectedEncoding === "utf-16le") {
      while (bytes.length >= 2 && bytes.at(-1) === 0 && bytes.at(-2) === 0) {
        bytes.length -= 2;
      }
    } else {
      while (bytes.at(-1) === 0) {
        bytes.pop();
      }
    }

    if (typeof TextDecoder === "undefined") {
      throw new Error("This environment does not provide TextDecoder");
    }
    return new TextDecoder(selectedEncoding).decode(new Uint8Array(bytes));
  }

  return { decodeAddresses };
});
