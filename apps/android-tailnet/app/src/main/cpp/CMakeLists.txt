cmake_minimum_required(VERSION 3.22.1)
project(codync_tailnet LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

set(CORE_SOURCES
    src/core.cpp
    src/http.cpp)

if(ANDROID)
    add_library(codync_tailnet SHARED
        ${CORE_SOURCES}
        src/jni_bridge.cpp)
    target_include_directories(codync_tailnet PRIVATE
        include
        src
        third_party)
    target_compile_options(codync_tailnet PRIVATE
        -Wall
        -Wextra
        -Wno-unused-parameter)
    target_link_options(codync_tailnet PRIVATE -Wl,-z,max-page-size=16384)
    find_library(ANDROID_LOG log)
    target_link_libraries(codync_tailnet ${ANDROID_LOG})
else()
    add_library(codync_core STATIC ${CORE_SOURCES})
    target_include_directories(codync_core PUBLIC include src third_party)

    add_executable(codync_core_test tests/core_test.cpp)
    target_link_libraries(codync_core_test codync_core)
    target_compile_options(codync_core_test PRIVATE -Wall -Wextra)
endif()
