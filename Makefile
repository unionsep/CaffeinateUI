CARGO ?= cargo
APP_BUNDLE := target/CaffeinateUI.app
APP_EXECUTABLE := $(APP_BUNDLE)/Contents/MacOS/caffeinateui
DEBUG_EXECUTABLE := target/debug/caffeinateui
APP_INFO_PLIST := packaging/macos/Info.plist
APP_ICON := resources/CaffeinateUI.icns

.PHONY: build app run clean

build:
	$(CARGO) build

app: build
	mkdir -p $(APP_BUNDLE)/Contents/MacOS $(APP_BUNDLE)/Contents/Resources
	cp $(APP_INFO_PLIST) $(APP_BUNDLE)/Contents/Info.plist
	cp $(APP_ICON) $(APP_BUNDLE)/Contents/Resources/CaffeinateUI.icns
	cp $(DEBUG_EXECUTABLE) $(APP_EXECUTABLE)

run:
	$(CARGO) run --bin caffeinateui

clean:
	$(CARGO) clean
