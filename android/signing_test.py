import pathlib
import tempfile
import unittest

from signing import patch_gradle_signing, _escape_property


class SigningConfigTests(unittest.TestCase):
    def test_injects_release_signing_and_is_idempotent(self):
        fixture = """plugins { id("com.android.application") }
android {
    buildTypes {
        getByName("debug") { isDebuggable = true }
        getByName("release") { isMinifyEnabled = true }
    }
}
"""
        with tempfile.TemporaryDirectory() as directory:
            path = pathlib.Path(directory) / "build.gradle.kts"
            path.write_text(fixture, encoding="utf-8")
            patch_gradle_signing(path)
            once = path.read_text(encoding="utf-8")
            patch_gradle_signing(path)
            twice = path.read_text(encoding="utf-8")
        self.assertEqual(once, twice)
        self.assertEqual(twice.count('create("release")'), 1)
        self.assertEqual(twice.count('signingConfig = signingConfigs.getByName("release")'), 1)
        self.assertIn("import java.io.FileInputStream", twice)
        self.assertIn("import java.util.Properties", twice)

    def test_adds_release_to_existing_signing_configs(self):
        fixture = """import java.util.Properties
android {
    signingConfigs {
        create("debug") { }
    }
    buildTypes {
        getByName("release") { isMinifyEnabled = true }
    }
}
"""
        with tempfile.TemporaryDirectory() as directory:
            path = pathlib.Path(directory) / "build.gradle.kts"
            path.write_text(fixture, encoding="utf-8")
            patch_gradle_signing(path)
            output = path.read_text(encoding="utf-8")
        self.assertIn('create("debug")', output)
        self.assertIn('create("release")', output)
        self.assertEqual(output.count("signingConfigs {"), 1)

    def test_escapes_java_properties_values(self):
        self.assertEqual(_escape_property(r" a:b=c\\d!"), r"\\ a\\:b\\=c\\\\\\\\d\\!")


if __name__ == "__main__":
    unittest.main()
