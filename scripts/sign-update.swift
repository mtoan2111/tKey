// SPDX-License-Identifier: GPL-2.0-or-later
// Build once on the release Mac. Only the verification key belongs in Git.
import CryptoKit
import Foundation
import Security

func fail(_ text: String) -> Never {
  FileHandle.standardError.write(Data((text + "\n").utf8))
  exit(1)
}

typealias SigningKey = Curve25519.Signing.PrivateKey
let publicFile = URL(fileURLWithPath: "core/update.pub")
let lookup: [String: Any] = [
  kSecClass as String: kSecClassGenericPassword,
  kSecAttrAccount as String: "mtoan2111/tKey",
  kSecAttrService as String: "vn.tkey.release.ed25519.v1",
]
let args = Array(CommandLine.arguments.dropFirst())
if args.isEmpty {
  fail(
    "Usage: build/tKey-sign --init | path/to/tKey-X.Y.Z-macOS.pkg path/to/tKey-X.Y.Z-Windows-x64.zip"
  )
}
if args == ["--init"] && FileManager.default.fileExists(atPath: publicFile.path) {
  fail("A public key already exists. Refusing to replace it.")
}
var query = lookup
query[kSecReturnData as String] = true
var result: CFTypeRef?
let status = SecItemCopyMatching(query as CFDictionary, &result)
let key: SigningKey
if status == errSecItemNotFound && args == ["--init"] {
  key = SigningKey()
  var entry = lookup
  entry[kSecValueData as String] = key.rawRepresentation
  entry[kSecAttrAccessible as String] = kSecAttrAccessibleWhenUnlockedThisDeviceOnly
  let added = SecItemAdd(entry as CFDictionary, nil)
  guard added == errSecSuccess else { fail("Cannot create signing key in Keychain (\(added)).") }
} else {
  guard status == errSecSuccess, let data = result as? Data else {
    fail("Signing key unavailable in Keychain (\(status)).")
  }
  key = try SigningKey(rawRepresentation: data)
}
if args == ["--init"] {
  try key.publicKey.rawRepresentation.write(to: publicFile, options: .withoutOverwriting)
  print("Saved only the public key to core/update.pub.")
  exit(0)
}
guard try Data(contentsOf: publicFile) == key.publicKey.rawRepresentation else {
  fail("Wrong signing key.")
}
for path in args {
  let file = URL(fileURLWithPath: path)
  let name = file.lastPathComponent
  guard
    name.range(
      of: #"^tKey-[0-9]+\.[0-9]+\.[0-9]+-(macOS\.pkg|Windows-(?:x64|x86|arm64)\.zip)$"#,
      options: .regularExpression) != nil
  else { fail("Unexpected filename: \(name)") }
  var message = Data("tKey-update-v1\n\(name)\n".utf8)
  message.append(try Data(contentsOf: file))
  let sig = try key.signature(for: message)
  guard key.publicKey.isValidSignature(sig, for: message) else { fail("Signature check failed.") }
  try sig.write(to: file.appendingPathExtension("sig"), options: .atomic)
  print("Signed \(name)")
}
