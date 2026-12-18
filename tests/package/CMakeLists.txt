# A separate project that downloads the packaged library and uses it, as other
# projects would. Jenkins runs it on every package; see "Use the packaged library"
# in README.md.
cmake_minimum_required(VERSION 3.25)
project(occt_bridge_package_test LANGUAGES C)

set(OCCT_BRIDGE_URL "" CACHE STRING "Address or path of the package")
set(OCCT_BRIDGE_SHA256 "" CACHE STRING "Checksum of the package")

include(FetchContent)
FetchContent_Declare(
    occt_bridge
    URL ${OCCT_BRIDGE_URL}
    URL_HASH SHA256=${OCCT_BRIDGE_SHA256}
)
FetchContent_MakeAvailable(occt_bridge)
find_package(OpenCascadeCBridge 0.1 REQUIRED PATHS ${occt_bridge_SOURCE_DIR} NO_DEFAULT_PATH)

add_executable(box_volume box_volume.c)
target_link_libraries(box_volume PRIVATE OpenCascadeCBridge::occt_bridge)

enable_testing()
add_test(NAME box_volume COMMAND box_volume)
set_tests_properties(box_volume PROPERTIES PASS_REGULAR_EXPRESSION "volume: 6000\\.0")

find_package(Python3 REQUIRED COMPONENTS Interpreter)
add_test(NAME occt_model_package
    COMMAND "${Python3_EXECUTABLE}" "${CMAKE_CURRENT_SOURCE_DIR}/model_smoke.py"
        "${occt_bridge_SOURCE_DIR}/bin/occt-model"
        "${CMAKE_CURRENT_SOURCE_DIR}/../../tools/model/bracket.request.json")
