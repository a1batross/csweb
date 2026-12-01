
cmake_minimum_required(VERSION 3.10)

set(CSWEB_SUPPORTED TRUE)
set(CSWEB_INCLUDE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/include")

if(ANDROID)
    set(CSWEB_OUTPUT_DIR
        "${CMAKE_SOURCE_DIR}/android/app/src/main/jniLibs/${ANDROID_ABI}"
    )
else()
    set(CSWEB_OUTPUT_DIR "${CMAKE_CURRENT_BINARY_DIR}")
endif()

if(ANDROID)
    if(ANDROID_ABI STREQUAL "arm64-v8a")
        set(CSWEB_BINARY "libcsweb_android_arm64.so")
        set(CSWEB_ANDROID_TRIPLE "aarch64-linux-android")
    elseif(ANDROID_ABI STREQUAL "armeabi-v7a")
        set(CSWEB_BINARY "libcsweb_android_armv7.so")
        set(CSWEB_ANDROID_TRIPLE "arm-linux-androideabi")
    # elseif(ANDROID_ABI STREQUAL "x86_64")
    #   set(CSWEB_BINARY "libcsweb_android_amd64.so")
    #   set(CSWEB_ANDROID_TRIPLE "x86_64-linux-android")
    # elseif(ANDROID_ABI STREQUAL "x86")
    #   set(CSWEB_BINARY "libcsweb_android_i686.so")
    #   set(CSWEB_ANDROID_TRIPLE "i686-linux-android")
    else()
        set(CSWEB_SUPPORTED FALSE)
        message(WARNING "Unsupported Android ABI: ${ANDROID_ABI}")
    endif()

elseif(WIN32)
    if(CMAKE_SIZEOF_VOID_P EQUAL 8)
        set(CSWEB_BINARY "csweb_amd64.dll")
    else()
    #   set(CSWEB_BINARY "csweb.dll")
        set(CSWEB_SUPPORTED FALSE)
        message(WARNING
            "CSWeb does not support Windows x86"
        )
    endif()


elseif(APPLE)
    if(CMAKE_OSX_ARCHITECTURES)
        list(LENGTH CMAKE_OSX_ARCHITECTURES CSWEB_ARCH_COUNT)

        if(CSWEB_ARCH_COUNT GREATER 1)
            set(CSWEB_SUPPORTED FALSE)
            message(WARNING
                "CSWeb does not support universal binaries"
            )
        endif()

        list(GET CMAKE_OSX_ARCHITECTURES 0 CSWEB_ARCH)
    elseif(CMAKE_SIZEOF_VOID_P EQUAL 8)
        set(CSWEB_ARCH "${CMAKE_SYSTEM_PROCESSOR}")
    endif()

    if(CSWEB_ARCH MATCHES "^(arm64|aarch64)$")
        set(CSWEB_BINARY "csweb_arm64.dylib")
    elseif(CSWEB_ARCH MATCHES "^(x86_64|amd64)$")
        set(CSWEB_BINARY "csweb_amd64.dylib")
    else()
        set(CSWEB_SUPPORTED FALSE)
        message(WARNING
            "Unsupported CSWeb macOS architecture: ${CSWEB_ARCH}"
        )
    endif()

elseif(UNIX)
    if(CMAKE_SIZEOF_VOID_P EQUAL 8)
        set(CSWEB_BINARY "csweb_amd64.so")
    else()
        set(CSWEB_BINARY "csweb.so")
    endif()

else()
    set(CSWEB_SUPPORTED FALSE)
    message(WARNING "Unsupported CSWeb platform: ${CMAKE_SYSTEM_NAME}")
endif()

# copy libc++_shared.so from ndk
if(ANDROID)
    if(CSWEB_ANDROID_TRIPLE)
        file(GLOB CSWEB_NDK_HOST_DIRS
            "${CMAKE_ANDROID_NDK}/toolchains/llvm/prebuilt/*"
        )

        set(CSWEB_LIBCXX_SOURCE "")

        foreach(CSWEB_NDK_HOST_DIR ${CSWEB_NDK_HOST_DIRS})
            set(CSWEB_LIBCXX_CANDIDATE
                "${CSWEB_NDK_HOST_DIR}/sysroot/usr/lib/${CSWEB_ANDROID_TRIPLE}/libc++_shared.so"
            )

            if(EXISTS "${CSWEB_LIBCXX_CANDIDATE}")
                set(CSWEB_LIBCXX_SOURCE "${CSWEB_LIBCXX_CANDIDATE}")
                break()
            endif()
        endforeach()

        if(NOT CSWEB_LIBCXX_SOURCE)
            message(FATAL_ERROR
                "libc++_shared.so not found in Android NDK for ${ANDROID_ABI}"
            )
        endif()

        file(MAKE_DIRECTORY "${CSWEB_OUTPUT_DIR}")

        configure_file(
            "${CSWEB_LIBCXX_SOURCE}"
            "${CSWEB_OUTPUT_DIR}/libc++_shared.so"
            COPYONLY
        )

        message(STATUS
            "Copied libc++_shared.so for ${ANDROID_ABI}"
        )
    endif()
endif()

if(NOT CSWEB_SUPPORTED)
    set(BUILD_CSWEB OFF CACHE BOOL "Build CSWeb library" FORCE)
    return()
endif()

set(CSWEB_LIBRARY "${CSWEB_OUTPUT_DIR}/${CSWEB_BINARY}")

file(MAKE_DIRECTORY "${CSWEB_OUTPUT_DIR}")
execute_process(
    COMMAND
        "${Python_EXECUTABLE}"
        "${CMAKE_CURRENT_SOURCE_DIR}/scripts/csweb_libs_download.py"
        --file "${CSWEB_BINARY}"
        --output "${CSWEB_LIBRARY}"

    RESULT_VARIABLE CSWEB_DOWNLOAD_RESULT
)

if(NOT CSWEB_DOWNLOAD_RESULT EQUAL 0)
    message(FATAL_ERROR "Failed to download: ${CSWEB_BINARY}")
endif()

add_library(csweb INTERFACE)

target_include_directories(csweb INTERFACE
    "${CSWEB_INCLUDE_DIR}"
)

if(NOT ANDROID)
    install(
        FILES "${CSWEB_LIBRARY}"
        DESTINATION "cstrike/cl_dlls"
    )
endif()
