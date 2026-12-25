CARGO ?= cargo
RUSTUP ?= rustup
APP_BUNDLE := target/Caffeinate UI.app
APP_EXECUTABLE := $(APP_BUNDLE)/Contents/MacOS/caffeinateui
UNIVERSAL_EXECUTABLE := target/universal/caffeinateui
ARM_TARGET := aarch64-apple-darwin
INTEL_TARGET := x86_64-apple-darwin
APP_INFO_PLIST := packaging/macos/Info.plist
APP_ICON := resources/CaffeinateUI.icns
DMG_OUTPUT ?= target/CaffeinateUI.dmg

.PHONY: build app dmg run clean

build:
	$(RUSTUP) target add $(ARM_TARGET) $(INTEL_TARGET)
	$(CARGO) build --release --target $(ARM_TARGET)
	$(CARGO) build --release --target $(INTEL_TARGET)
	mkdir -p target/universal
	lipo -create \
	  target/$(ARM_TARGET)/release/caffeinateui \
	  target/$(INTEL_TARGET)/release/caffeinateui \
	  -output "$(UNIVERSAL_EXECUTABLE)"

app: build
	mkdir -p "$(APP_BUNDLE)/Contents/MacOS" "$(APP_BUNDLE)/Contents/Resources"
	cp $(APP_INFO_PLIST) "$(APP_BUNDLE)/Contents/Info.plist"
	cp $(APP_ICON) "$(APP_BUNDLE)/Contents/Resources/CaffeinateUI.icns"
	cp "$(UNIVERSAL_EXECUTABLE)" "$(APP_EXECUTABLE)"
	codesign --force --sign - "$(APP_BUNDLE)"

dmg: app
	@set -eu; \
	  staging_dir=$$(mktemp -d); \
	  trap 'rm -rf "$$staging_dir"' EXIT; \
	  cp -R "$(APP_BUNDLE)" "$$staging_dir/"; \
	  ln -s /Applications "$$staging_dir/Applications"; \
	  hdiutil create -volname "Caffeinate UI" -srcfolder "$$staging_dir" \
	    -ov -format UDZO "$(DMG_OUTPUT)"

run:
	$(CARGO) run --bin caffeinateui

clean:
	$(CARGO) clean
