CARGO ?= cargo
APP_BUNDLE := target/Caffeinate UI.app
APP_EXECUTABLE := $(APP_BUNDLE)/Contents/MacOS/caffeinateui
DEBUG_EXECUTABLE := target/debug/caffeinateui
APP_INFO_PLIST := packaging/macos/Info.plist
APP_ICON := resources/CaffeinateUI.icns

.PHONY: build app run clean

build:
	$(CARGO) build

app: build
	mkdir -p "$(APP_BUNDLE)/Contents/MacOS" "$(APP_BUNDLE)/Contents/Resources"
	cp $(APP_INFO_PLIST) "$(APP_BUNDLE)/Contents/Info.plist"
	cp $(APP_ICON) "$(APP_BUNDLE)/Contents/Resources/CaffeinateUI.icns"
	cp $(DEBUG_EXECUTABLE) "$(APP_EXECUTABLE)"
	codesign --force --sign - "$(APP_BUNDLE)"

run:
	$(CARGO) run --bin caffeinateui

clean:
	$(CARGO) clean
