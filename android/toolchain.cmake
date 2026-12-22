# The NDK's own, for the C and C++ cargo has CMake build (mGBA, melonDS, libdatachannel).
set(ANDROID_ABI arm64-v8a)
set(ANDROID_PLATFORM android-26)
set(ANDROID_STL c++_shared)
include("$ENV{ANDROID_NDK_HOME}/build/cmake/android.toolchain.cmake")
