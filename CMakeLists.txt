cmake_minimum_required(VERSION 3.25)

project(opencascade_c_bridge VERSION 0.1.0 LANGUAGES C CXX)

include(CTest)
include(GNUInstallDirs)

find_package(
    OpenCASCADE REQUIRED
    COMPONENTS FoundationClasses ModelingData ModelingAlgorithms
)
# Text outlines: FreeType glyphs and fontconfig family lookup, both headless.
find_package(Freetype REQUIRED)
find_package(Fontconfig REQUIRED)
set(
    OCCT_BRIDGE_OCCT_VERSION
    "${OpenCASCADE_MAJOR_VERSION}.${OpenCASCADE_MINOR_VERSION}.${OpenCASCADE_MAINTENANCE_VERSION}"
)
if(OCCT_BRIDGE_OCCT_VERSION VERSION_LESS 7.9.0)
    message(FATAL_ERROR "OCCT 7.9.0 or newer is required; found ${OCCT_BRIDGE_OCCT_VERSION}")
endif()

add_library(
    occt_bridge SHARED
    src/core.cpp
    src/session.cpp
    src/primitives.cpp
    src/wires.cpp
    src/construction.cpp
    src/profile_loft.cpp
    src/constrained_loft.cpp
    src/wire_partition.cpp
    src/wire_alignment.cpp
    src/extrusion_limits.cpp
    src/sketch_ops.cpp
    src/recipes.cpp
    src/solids.cpp
    src/operations.cpp
    src/edge_treatments.cpp
    src/draft.cpp
    src/offsets.cpp
    src/defeaturing.cpp
    src/replace_face.cpp
    src/mirror.cpp
    src/inspection.cpp
    src/geometry_queries.cpp
    src/measurements.cpp
    src/surface_radius.cpp
    src/surface_projection.cpp
    src/text.cpp
    src/planar_regions.cpp
    src/face_pull.cpp
    src/sweep.cpp
    src/sheet_cutters.cpp
    src/step_assembly.cpp
    src/step_pmi.cpp
    src/projection.cpp
    src/curve_export.cpp
    src/spline_refinement.cpp
    src/curve_intersections.cpp
    src/line_spline_intersections.cpp
    src/mesh.cpp
    src/history.cpp
    src/open_profile.cpp
    src/rib_support.cpp
    src/curvature.cpp
    src/exchange.cpp
    src/shape_validator.cpp
)
add_library(OpenCascadeCBridge::occt_bridge ALIAS occt_bridge)

target_compile_features(occt_bridge PRIVATE cxx_std_17)
target_compile_definitions(occt_bridge PRIVATE OCCT_BRIDGE_BUILD_SHARED)
target_compile_options(
    occt_bridge PRIVATE
    $<$<CXX_COMPILER_ID:GNU,Clang>:-Wall;-Wextra;-Wpedantic;-Werror>
)
target_include_directories(
    occt_bridge
    PUBLIC
        $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
        $<INSTALL_INTERFACE:${CMAKE_INSTALL_INCLUDEDIR}>
    PRIVATE
        ${OpenCASCADE_INCLUDE_DIR}
)
set(
    OCCT_BRIDGE_OCCT_LIBRARIES
    TKernel
    TKMath
    TKG2d
    TKG3d
    TKGeomBase
    TKGeomAlgo
    TKBRep
    TKPrim
    TKTopAlgo
    TKBool
    TKFillet
    TKOffset
    TKXSBase
    TKDESTEP
    TKXCAF
    TKLCAF
    TKCAF
    TKCDF
    TKMesh
    TKHLR
    TKDESTL
    TKShHealing
)
target_link_libraries(occt_bridge PRIVATE ${OCCT_BRIDGE_OCCT_LIBRARIES} Freetype::Freetype Fontconfig::Fontconfig)
set_target_properties(
    occt_bridge PROPERTIES
    CXX_VISIBILITY_PRESET hidden
    VISIBILITY_INLINES_HIDDEN YES
    VERSION ${PROJECT_VERSION}
    SOVERSION 1
)

if(UNIX AND NOT APPLE)
    target_link_options(
        occt_bridge PRIVATE
        "LINKER:--version-script,${CMAKE_CURRENT_SOURCE_DIR}/src/exports.map"
    )
endif()

if(BUILD_TESTING)
    add_executable(occt_bridge_c_test tests/c_api_test.c)
    target_compile_options(
        occt_bridge_c_test PRIVATE
        $<$<C_COMPILER_ID:GNU,Clang>:-Wall;-Wextra;-Wpedantic;-Werror>
    )
    target_link_libraries(occt_bridge_c_test PRIVATE OpenCascadeCBridge::occt_bridge m)
    add_test(NAME occt_bridge_c_api COMMAND occt_bridge_c_test)

    add_executable(occt_bridge_c_errors_test tests/c_api_errors_test.c)
    target_compile_options(
        occt_bridge_c_errors_test PRIVATE
        $<$<C_COMPILER_ID:GNU,Clang>:-Wall;-Wextra;-Wpedantic;-Werror>
    )
    target_link_libraries(occt_bridge_c_errors_test PRIVATE OpenCascadeCBridge::occt_bridge m)
    add_test(NAME occt_bridge_c_api_errors COMMAND occt_bridge_c_errors_test)

    # Internal validator, compiled in directly because the library hides it.
    add_executable(occt_bridge_shape_validator_test tests/shape_validator_test.cpp src/shape_validator.cpp)
    target_compile_features(occt_bridge_shape_validator_test PRIVATE cxx_std_17)
    target_compile_options(
        occt_bridge_shape_validator_test PRIVATE
        $<$<CXX_COMPILER_ID:GNU,Clang>:-Wall;-Wextra;-Wpedantic;-Werror>
    )
    target_include_directories(occt_bridge_shape_validator_test PRIVATE ${OpenCASCADE_INCLUDE_DIR})
    target_link_libraries(occt_bridge_shape_validator_test PRIVATE ${OCCT_BRIDGE_OCCT_LIBRARIES})
    add_test(NAME occt_bridge_shape_validator COMMAND occt_bridge_shape_validator_test)

    # Force handle-space exhaustion to verify transactional multi-output APIs.
    add_executable(occt_bridge_handle_transaction_test tests/handle_transaction_test.cpp)
    target_compile_features(occt_bridge_handle_transaction_test PRIVATE cxx_std_17)
    target_compile_options(occt_bridge_handle_transaction_test PRIVATE $<$<CXX_COMPILER_ID:GNU,Clang>:-Wall;-Wextra;-Wpedantic;-Werror>)
    target_include_directories(occt_bridge_handle_transaction_test PRIVATE src ${OpenCASCADE_INCLUDE_DIR})
    target_link_libraries(occt_bridge_handle_transaction_test PRIVATE OpenCascadeCBridge::occt_bridge ${OCCT_BRIDGE_OCCT_LIBRARIES})
    add_test(NAME occt_bridge_handle_transactions COMMAND occt_bridge_handle_transaction_test)

    add_executable(occt_bridge_curve_parameter_test tests/curve_parameter_test.cpp)
    target_compile_features(occt_bridge_curve_parameter_test PRIVATE cxx_std_17)
    target_compile_options(occt_bridge_curve_parameter_test PRIVATE $<$<CXX_COMPILER_ID:GNU,Clang>:-Wall;-Wextra;-Wpedantic;-Werror>)
    target_include_directories(occt_bridge_curve_parameter_test PRIVATE src ${OpenCASCADE_INCLUDE_DIR})
    target_link_libraries(occt_bridge_curve_parameter_test PRIVATE OpenCascadeCBridge::occt_bridge ${OCCT_BRIDGE_OCCT_LIBRARIES})
    add_test(NAME occt_bridge_curve_parameters COMMAND occt_bridge_curve_parameter_test)

    # Read STEP assemblies back through XCAF to verify structure, names, and colors.
    add_executable(occt_bridge_step_assembly_test tests/step_assembly_test.cpp)
    target_compile_features(occt_bridge_step_assembly_test PRIVATE cxx_std_17)
    target_compile_options(occt_bridge_step_assembly_test PRIVATE $<$<CXX_COMPILER_ID:GNU,Clang>:-Wall;-Wextra;-Wpedantic;-Werror>)
    target_include_directories(occt_bridge_step_assembly_test PRIVATE ${OpenCASCADE_INCLUDE_DIR})
    target_link_libraries(occt_bridge_step_assembly_test PRIVATE OpenCascadeCBridge::occt_bridge ${OCCT_BRIDGE_OCCT_LIBRARIES})
    add_test(NAME occt_bridge_step_assembly
        COMMAND occt_bridge_step_assembly_test ${CMAKE_CURRENT_BINARY_DIR}/step-assembly-test.step)

    # Exercise the hidden read-back API against altered PMI expectations.
    add_executable(occt_bridge_step_pmi_verification_test tests/step_pmi_verification_test.cpp src/step_pmi.cpp)
    target_compile_features(occt_bridge_step_pmi_verification_test PRIVATE cxx_std_17)
    target_compile_options(occt_bridge_step_pmi_verification_test PRIVATE $<$<CXX_COMPILER_ID:GNU,Clang>:-Wall;-Wextra;-Wpedantic;-Werror>)
    target_include_directories(occt_bridge_step_pmi_verification_test PRIVATE src ${OpenCASCADE_INCLUDE_DIR})
    target_link_libraries(occt_bridge_step_pmi_verification_test PRIVATE OpenCascadeCBridge::occt_bridge ${OCCT_BRIDGE_OCCT_LIBRARIES})
    add_test(NAME occt_bridge_step_pmi_verification
        COMMAND occt_bridge_step_pmi_verification_test ${CMAKE_CURRENT_BINARY_DIR}/step-pmi-verification.step)

    # Concurrent STEP reads and writes from independent sessions.
    find_package(Threads REQUIRED)
    add_executable(occt_bridge_step_concurrency_test tests/step_concurrency_test.c)
    target_compile_definitions(occt_bridge_step_concurrency_test PRIVATE _POSIX_C_SOURCE=200809L)
    target_compile_options(
        occt_bridge_step_concurrency_test PRIVATE
        $<$<C_COMPILER_ID:GNU,Clang>:-Wall;-Wextra;-Wpedantic;-Werror>
    )
    target_link_libraries(occt_bridge_step_concurrency_test PRIVATE OpenCascadeCBridge::occt_bridge Threads::Threads)
    add_test(NAME occt_bridge_step_concurrency
        COMMAND occt_bridge_step_concurrency_test
            ${CMAKE_CURRENT_SOURCE_DIR}/tests/fixtures/bowtie_face.step ${CMAKE_CURRENT_BINARY_DIR})
endif()

install(
    TARGETS occt_bridge
    EXPORT OpenCascadeCBridgeTargets
    LIBRARY DESTINATION ${CMAKE_INSTALL_LIBDIR}
    RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR}
)
install(FILES include/occt_bridge.h DESTINATION ${CMAKE_INSTALL_INCLUDEDIR})
install(FILES LICENSE DESTINATION ${CMAKE_INSTALL_DATADIR}/${PROJECT_NAME})

# Lets other projects use find_package(OpenCascadeCBridge).
include(CMakePackageConfigHelpers)
set(OCCT_BRIDGE_CMAKE_DIR ${CMAKE_INSTALL_LIBDIR}/cmake/OpenCascadeCBridge)
configure_package_config_file(
    cmake/OpenCascadeCBridgeConfig.cmake.in
    ${CMAKE_CURRENT_BINARY_DIR}/OpenCascadeCBridgeConfig.cmake
    INSTALL_DESTINATION ${OCCT_BRIDGE_CMAKE_DIR}
)
write_basic_package_version_file(
    ${CMAKE_CURRENT_BINARY_DIR}/OpenCascadeCBridgeConfigVersion.cmake
    COMPATIBILITY SameMinorVersion
)
install(
    EXPORT OpenCascadeCBridgeTargets
    NAMESPACE OpenCascadeCBridge::
    DESTINATION ${OCCT_BRIDGE_CMAKE_DIR}
)
install(
    FILES
        ${CMAKE_CURRENT_BINARY_DIR}/OpenCascadeCBridgeConfig.cmake
        ${CMAKE_CURRENT_BINARY_DIR}/OpenCascadeCBridgeConfigVersion.cmake
    DESTINATION ${OCCT_BRIDGE_CMAKE_DIR}
)
