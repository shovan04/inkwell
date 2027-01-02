BUILD_DIR ?= build
CMAKE ?= cmake
ARCH ?=
CMAKE_ARGS ?=

.PHONY: all configure build install package clean build-mac build-win build-linux build-all
all: build
configure:
	$(CMAKE) -S . -B "$(BUILD_DIR)" $(CMAKE_ARGS)
build: configure
	$(CMAKE) --build "$(BUILD_DIR)" --config Release
install: build
	$(CMAKE) --install "$(BUILD_DIR)" --config Release
package: build
	$(CMAKE) --build "$(BUILD_DIR)" --config Release --target package
clean:
	$(CMAKE) -E rm -rf "$(BUILD_DIR)"

# ARCH accepts x86 (x86-64), arm (arm64), or both separated by spaces.
build-mac build-win build-linux build-all:
	@$(CMAKE) "-DPLATFORM=$(patsubst build-%,%,$@)" "-DARCH=$(ARCH)" -P cmake/BuildPlatform.cmake
