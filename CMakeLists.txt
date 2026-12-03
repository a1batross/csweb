set(CSWEB_INCLUDE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/include")
set(CSWEB_LIBRARY_PATH "" CACHE FILEPATH "Use this locally built csweb library instead of downloading a prebuilt one")

option(CSWEB_FORCE_DOWNLOAD "Re-download csweb binary even if it already exists" OFF)

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------

# Normalizes a processor name to amd64 / arm64, otherwise returns it lowercased.
function(_csweb_normalize_arch RAW OUT)
    string(TOLOWER "${RAW}" _arch)
    if(_arch MATCHES "^(x86_64|amd64|x64)$")
        set(${OUT} "amd64" PARENT_SCOPE)
    elseif(_arch MATCHES "^(arm64|aarch64)$")
        set(${OUT} "arm64" PARENT_SCOPE)
    else()
        set(${OUT} "${_arch}" PARENT_SCOPE)
    endif()
endfunction()

# Records why the current target is not supported.
# Usage: _csweb_unsupported(<architecture|platform> "<value>")
function(_csweb_unsupported KIND VALUE)
    set(CSWEB_UNSUPPORTED_REASON "Unsupported ${KIND}: ${VALUE}" PARENT_SCOPE)
endfunction()

math(EXPR CSWEB_POINTER_BITS "${CMAKE_SIZEOF_VOID_P} * 8")

# ---------------------------------------------------------------------------
# Select binary
# ---------------------------------------------------------------------------

set(CSWEB_BINARY "")
set(CSWEB_ANDROID_TRIPLE "")
set(CSWEB_UNSUPPORTED_REASON "")

if(ANDROID)

    if(ANDROID_ABI STREQUAL "arm64-v8a")
        set(CSWEB_BINARY "libcsweb_android_arm64.so")
        set(CSWEB_ANDROID_TRIPLE "aarch64-linux-android")
    elseif(ANDROID_ABI STREQUAL "armeabi-v7a")
        set(CSWEB_BINARY "libcsweb_android_armv7.so")
        set(CSWEB_ANDROID_TRIPLE "arm-linux-androideabi")
    # TODO: x86_64 -> libcsweb_android_amd64.so, x86_64-linux-android
    # TODO: x86    -> libcsweb_android_i686.so,  i686-linux-android
    else()
        _csweb_unsupported(architecture "${ANDROID_ABI}")
    endif()

elseif(APPLE)

    if(IOS)
        _csweb_unsupported(platform "iOS")
    else()
        set(CSWEB_ARCH_RAW "${CMAKE_SYSTEM_PROCESSOR}")

        if(CMAKE_OSX_ARCHITECTURES)
            list(LENGTH CMAKE_OSX_ARCHITECTURES CSWEB_ARCH_COUNT)
            if(CSWEB_ARCH_COUNT GREATER 1)
                _csweb_unsupported(architecture "universal binary (${CMAKE_OSX_ARCHITECTURES})")
            else()
                list(GET CMAKE_OSX_ARCHITECTURES 0 CSWEB_ARCH_RAW)
            endif()
        endif()

        if(NOT CSWEB_UNSUPPORTED_REASON)
            _csweb_normalize_arch("${CSWEB_ARCH_RAW}" CSWEB_ARCH)
            if(CSWEB_ARCH STREQUAL "arm64")
                set(CSWEB_BINARY "csweb_arm64.dylib")
            elseif(CSWEB_ARCH STREQUAL "amd64")
                set(CSWEB_BINARY "csweb_amd64.dylib")
            else()
                _csweb_unsupported(architecture "${CSWEB_ARCH_RAW}")
            endif()
        endif()
    endif()

elseif(WIN32)

    _csweb_normalize_arch("${CMAKE_SYSTEM_PROCESSOR}" CSWEB_ARCH)
    if(CSWEB_ARCH STREQUAL "amd64" AND CMAKE_SIZEOF_VOID_P EQUAL 8)
        set(CSWEB_BINARY "csweb_amd64.dll")
    # TODO: x86   -> csweb.dll
    # TODO: arm64 -> csweb_arm64.dll
    else()
        _csweb_unsupported(architecture "${CMAKE_SYSTEM_PROCESSOR} (${CSWEB_POINTER_BITS}-bit)")
    endif()

elseif(UNIX)

    _csweb_normalize_arch("${CMAKE_SYSTEM_PROCESSOR}" CSWEB_ARCH)
    if(CSWEB_ARCH STREQUAL "amd64" AND CMAKE_SIZEOF_VOID_P EQUAL 8)
        set(CSWEB_BINARY "csweb_amd64.so")
    # TODO: x86   -> csweb.so
    # TODO: arm64 -> csweb_arm64.so
    else()
        _csweb_unsupported(architecture "${CMAKE_SYSTEM_PROCESSOR} (${CSWEB_POINTER_BITS}-bit)")
    endif()

else()

    _csweb_unsupported(platform "${CMAKE_SYSTEM_NAME}")

endif()

if(CSWEB_UNSUPPORTED_REASON)
    set(BUILD_CSWEB OFF CACHE BOOL "Build csweb library." FORCE)
    message(WARNING "${CSWEB_UNSUPPORTED_REASON}")
    return()
endif()

# ---------------------------------------------------------------------------
# Output directory
# ---------------------------------------------------------------------------

if(ANDROID)
    set(CSWEB_OUTPUT_DIR
        "${CMAKE_SOURCE_DIR}/android/app/src/main/jniLibs/${ANDROID_ABI}")
else()
    set(CSWEB_OUTPUT_DIR "${CMAKE_CURRENT_BINARY_DIR}")
endif()

set(CSWEB_LIBRARY "${CSWEB_OUTPUT_DIR}/${CSWEB_BINARY}")
file(MAKE_DIRECTORY "${CSWEB_OUTPUT_DIR}")

# ---------------------------------------------------------------------------
# Android: libc++_shared.so (required by the prebuilt library)
# ---------------------------------------------------------------------------

if(ANDROID)
    set(CSWEB_NDK_ROOT "")
    foreach(_candidate
            "${CMAKE_ANDROID_NDK}"
            "${ANDROID_NDK}"
            "$ENV{ANDROID_NDK_ROOT}"
            "$ENV{ANDROID_NDK_HOME}")
        if(_candidate AND EXISTS "${_candidate}")
            set(CSWEB_NDK_ROOT "${_candidate}")
            break()
        endif()
    endforeach()

    if(NOT CSWEB_NDK_ROOT)
        message(FATAL_ERROR "Android NDK root not found "
            "(checked CMAKE_ANDROID_NDK, ANDROID_NDK, ANDROID_NDK_ROOT, ANDROID_NDK_HOME)")
    endif()

    if(CMAKE_ANDROID_NDK_TOOLCHAIN_HOST_TAG)
        set(CSWEB_NDK_HOST_DIRS
            "${CSWEB_NDK_ROOT}/toolchains/llvm/prebuilt/${CMAKE_ANDROID_NDK_TOOLCHAIN_HOST_TAG}")
    else()
        file(GLOB CSWEB_NDK_HOST_DIRS "${CSWEB_NDK_ROOT}/toolchains/llvm/prebuilt/*")
    endif()

    set(CSWEB_LIBCXX_SOURCE "")
    foreach(_host_dir ${CSWEB_NDK_HOST_DIRS})
        set(_candidate
            "${_host_dir}/sysroot/usr/lib/${CSWEB_ANDROID_TRIPLE}/libc++_shared.so")
        if(EXISTS "${_candidate}")
            set(CSWEB_LIBCXX_SOURCE "${_candidate}")
            break()
        endif()
    endforeach()

    if(NOT CSWEB_LIBCXX_SOURCE)
        message(FATAL_ERROR
            "libc++_shared.so not found in Android NDK for ${ANDROID_ABI} "
            "(NDK root: ${CSWEB_NDK_ROOT})")
    endif()

    configure_file(
        "${CSWEB_LIBCXX_SOURCE}"
        "${CSWEB_OUTPUT_DIR}/libc++_shared.so"
        COPYONLY)

    message(STATUS "Copied libc++_shared.so for ${ANDROID_ABI}")
endif()

# ---------------------------------------------------------------------------
# Download prebuilt binary
# ---------------------------------------------------------------------------

if(CSWEB_LIBRARY_PATH)
    if(NOT EXISTS "${CSWEB_LIBRARY_PATH}")
        message(FATAL_ERROR "CSWEB_LIBRARY_PATH does not exist: ${CSWEB_LIBRARY_PATH}")
    endif()
    configure_file("${CSWEB_LIBRARY_PATH}" "${CSWEB_LIBRARY}" COPYONLY)
elseif(NOT Python_EXECUTABLE)
    find_package(Python REQUIRED COMPONENTS Interpreter)
endif()

if(NOT CSWEB_LIBRARY_PATH)
    set(CSWEB_DOWNLOAD_SCRIPT "${CMAKE_CURRENT_SOURCE_DIR}/scripts/csweb_lib_download.py")
    set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${CSWEB_DOWNLOAD_SCRIPT}")

    set(CSWEB_DOWNLOAD_ARGS
        --file "${CSWEB_BINARY}"
        --output "${CSWEB_LIBRARY}")

    if(CSWEB_FORCE_DOWNLOAD)
        list(APPEND CSWEB_DOWNLOAD_ARGS --force)
    endif()
    
    execute_process(
        COMMAND "${Python_EXECUTABLE}" "${CSWEB_DOWNLOAD_SCRIPT}" ${CSWEB_DOWNLOAD_ARGS}
        RESULT_VARIABLE CSWEB_DOWNLOAD_RESULT
    )

    if(NOT CSWEB_DOWNLOAD_RESULT EQUAL 0)
        message(FATAL_ERROR "Failed to download ${CSWEB_BINARY}")
    endif()
endif()

# ---------------------------------------------------------------------------
# Target
# ---------------------------------------------------------------------------

add_library(csweb INTERFACE)
add_library(csweb::csweb ALIAS csweb)

target_include_directories(csweb INTERFACE "${CSWEB_INCLUDE_DIR}")

set(CSWEB_LIBRARY "${CSWEB_LIBRARY}" PARENT_SCOPE)
set(CSWEB_BINARY  "${CSWEB_BINARY}"  PARENT_SCOPE)

if(NOT ANDROID)
    install(
        FILES "${CSWEB_LIBRARY}"
        DESTINATION "cstrike/cl_dlls")
endif()