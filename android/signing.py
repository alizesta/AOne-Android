"""Configure the fixed Avan Android Release keystore in Tauri's generated Gradle project."""
from __future__ import annotations

import base64
import hashlib
import os
import pathlib
import re
import subprocess
import tempfile


def _find_matching_brace(source: str, opening: int) -> int:
    depth = 0
    quote = None
    escaped = False
    line_comment = False
    block_comment = False
    i = opening
    while i < len(source):
        ch = source[i]
        nxt = source[i + 1] if i + 1 < len(source) else ""
        if line_comment:
            if ch == "\n":
                line_comment = False
        elif block_comment:
            if ch == "*" and nxt == "/":
                block_comment = False
                i += 1
        elif quote:
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == quote:
                quote = None
        elif ch == "/" and nxt == "/":
            line_comment = True
            i += 1
        elif ch == "/" and nxt == "*":
            block_comment = True
            i += 1
        elif ch in ('"', "'"):
            quote = ch
        elif ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise RuntimeError("Unbalanced braces in generated Android Gradle file")


def patch_gradle_signing(gradle_path: pathlib.Path) -> None:
    source = gradle_path.read_text(encoding="utf-8")
    imports = []
    for line in ("import java.io.FileInputStream", "import java.util.Properties"):
        if line not in source:
            imports.append(line)
    if imports:
        source = "\n".join(imports) + "\n" + source

    config_block = """    // AVAN_RELEASE_SIGNING_BEGIN
    create("release") {
        val signingPropertiesFile = rootProject.file("keystore.properties")
        require(signingPropertiesFile.isFile) { "Avan release keystore.properties is missing" }
        val signingProperties = Properties()
        FileInputStream(signingPropertiesFile).use { signingProperties.load(it) }
        keyAlias = signingProperties.getProperty("keyAlias")
            ?: error("Avan release keyAlias is missing")
        keyPassword = signingProperties.getProperty("keyPassword")
            ?: error("Avan release keyPassword is missing")
        storePassword = signingProperties.getProperty("storePassword")
            ?: error("Avan release storePassword is missing")
        storeFile = file(signingProperties.getProperty("storeFile")
            ?: error("Avan release storeFile is missing"))
    }
    // AVAN_RELEASE_SIGNING_END
"""
    if "AVAN_RELEASE_SIGNING_BEGIN" not in source:
        signing_match = re.search(r"(?m)^\s*signingConfigs\s*\{", source)
        if signing_match:
            open_brace = source.find("{", signing_match.start())
            close_brace = _find_matching_brace(source, open_brace)
            signing_body = source[open_brace + 1:close_brace]
            if re.search(r'create\(["\']release["\']\)\s*\{', signing_body):
                raise RuntimeError("Generated signingConfigs already defines release; refusing to duplicate it")
            source = source[:close_brace] + "\n" + config_block.rstrip() + "\n" + source[close_brace:]
        else:
            build_types = re.search(r"(?m)^\s*buildTypes\s*\{", source)
            if not build_types:
                raise RuntimeError("Generated app/build.gradle.kts has no buildTypes block")
            block = "    signingConfigs {\n" + config_block + "    }\n\n"
            source = source[:build_types.start()] + block + source[build_types.start():]

    build_types_match = re.search(r"(?m)^\s*buildTypes\s*\{", source)
    if not build_types_match:
        raise RuntimeError("Generated app/build.gradle.kts has no buildTypes block")
    build_types_open = source.find("{", build_types_match.start())
    build_types_close = _find_matching_brace(source, build_types_open)
    build_types_source = source[build_types_open + 1:build_types_close]
    release_match = re.search(r'(?:getByName|create)\(["\']release["\']\)\s*\{', build_types_source)
    if not release_match:
        raise RuntimeError("Generated Android buildTypes has no release buildType")
    open_brace = build_types_open + 1 + build_types_source.find("{", release_match.start())
    close_brace = _find_matching_brace(source, open_brace)
    release_body = source[open_brace + 1:close_brace]
    signing_line = 'signingConfig = signingConfigs.getByName("release")'
    if signing_line not in release_body:
        release_body = re.sub(
            r"(?m)^\s*signingConfig\s*=.*$\n?",
            "",
            release_body,
        )
        release_body = "\n" + signing_line + release_body
        source = source[:open_brace + 1] + release_body + source[close_brace:]
    gradle_path.write_text(source, encoding="utf-8")


def _escape_property(value: str) -> str:
    out = []
    for index, char in enumerate(value):
        if char == "\\":
            out.append("\\\\")
        elif char == "\t":
            out.append("\\t")
        elif char == "\n":
            out.append("\\n")
        elif char == "\r":
            out.append("\\r")
        elif char == "\f":
            out.append("\\f")
        elif char in "=:#!":
            out.append("\\" + char)
        elif char == " " and index == 0:
            out.append("\\ ")
        else:
            out.append(char)
    return "".join(out)


def configure_release_signing(app_dir: pathlib.Path) -> None:
    names = (
        "AVAN_RELEASE_KEYSTORE_BASE64",
        "AVAN_RELEASE_STORE_PASSWORD",
        "AVAN_RELEASE_KEY_PASSWORD",
        "AVAN_RELEASE_KEY_ALIAS",
        "AVAN_RELEASE_CERT_SHA256",
    )
    values = {name: os.environ.get(name, "") for name in names}
    missing = [name for name, value in values.items() if not value.strip()]
    if missing:
        raise RuntimeError("Missing required GitHub signing configuration: " + ", ".join(missing))

    try:
        keystore_bytes = base64.b64decode("".join(values["AVAN_RELEASE_KEYSTORE_BASE64"].split()), validate=True)
    except (ValueError, base64.binascii.Error) as error:
        raise RuntimeError("AVAN_RELEASE_KEYSTORE_BASE64 is not valid Base64") from error
    if not keystore_bytes:
        raise RuntimeError("Decoded Avan release keystore is empty")

    runner_temp = pathlib.Path(os.environ.get("RUNNER_TEMP", tempfile.gettempdir()))
    runner_temp.mkdir(parents=True, exist_ok=True)
    keystore_path = runner_temp / "avan-release.keystore"
    keystore_path.write_bytes(keystore_bytes)
    keystore_path.chmod(0o600)

    try:
        exported = subprocess.run(
            [
                "keytool", "-exportcert", "-keystore", str(keystore_path),
                "-storepass", values["AVAN_RELEASE_STORE_PASSWORD"],
                "-alias", values["AVAN_RELEASE_KEY_ALIAS"],
            ],
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        ).stdout
    except subprocess.CalledProcessError as error:
        raise RuntimeError(
            "Could not open Avan release keystore with the configured store password and alias"
        ) from error

    actual = hashlib.sha256(exported).hexdigest().upper()
    expected = re.sub(r"[^0-9A-Fa-f]", "", values["AVAN_RELEASE_CERT_SHA256"]).upper()
    if not re.fullmatch(r"[0-9A-F]{64}", expected):
        raise RuntimeError("AVAN_RELEASE_CERT_SHA256 must contain a SHA-256 fingerprint")
    if actual != expected:
        raise RuntimeError(f"Avan release certificate mismatch: expected={expected} actual={actual}")

    properties = {
        "keyAlias": values["AVAN_RELEASE_KEY_ALIAS"],
        "keyPassword": values["AVAN_RELEASE_KEY_PASSWORD"],
        "storePassword": values["AVAN_RELEASE_STORE_PASSWORD"],
        "storeFile": str(keystore_path.resolve()),
    }
    # Gradle rootProject is gen/android, one level above the app module.\n    properties_path = app_dir.parent / "keystore.properties"
    properties_path.write_text(
        "".join(f"{key}={_escape_property(value)}\n" for key, value in properties.items()),
        encoding="utf-8",
    )
    properties_path.chmod(0o600)

    gradle_path = app_dir / "build.gradle.kts"
    if not gradle_path.is_file():
        raise RuntimeError(f"Generated Android app Gradle file is missing: {gradle_path}")
    patch_gradle_signing(gradle_path)
    print(f"[Android] Avan Release signing configured; certificate SHA-256={actual}")
