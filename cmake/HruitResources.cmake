# Hruit resource helper for CMake projects.
# Copies an assets directory into the build tree without requiring an install
# step on the target machine.
function(hruit_copy_resources SOURCE_DIR TARGET_NAME)
    if (NOT IS_DIRECTORY "${SOURCE_DIR}")
        message(STATUS "Hruit resources: no directory at ${SOURCE_DIR}")
        return()
    endif()
    set(DEST_DIR "${CMAKE_BINARY_DIR}/resources")
    add_custom_target(${TARGET_NAME} ALL
        COMMAND ${CMAKE_COMMAND} -E make_directory "${DEST_DIR}"
        COMMAND ${CMAKE_COMMAND} -E copy_directory "${SOURCE_DIR}" "${DEST_DIR}"
        COMMENT "Copying Hruit application resources")
endfunction()
