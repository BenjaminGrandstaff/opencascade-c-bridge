#include <occt_bridge.h>
#include <stdio.h>

int main(void) {
    occt_bridge_session_t* session = NULL;
    occt_bridge_shape_id_t box = OCCT_BRIDGE_INVALID_SHAPE_ID;
    double volume = 0.0;
    occt_bridge_status_t status =
        occt_bridge_session_create(occt_bridge_abi_version(), &session);
    if (status == OCCT_BRIDGE_OK) {
        status = occt_bridge_create_box(
            session, (occt_bridge_vec3_t){0.0, 0.0, 0.0},
            (occt_bridge_vec3_t){10.0, 20.0, 30.0}, &box);
    }
    if (status == OCCT_BRIDGE_OK) {
        status = occt_bridge_shape_volume(session, box, &volume);
    }
    (void)printf("%s, volume: %.1f\n", occt_bridge_status_string(status), volume);
    occt_bridge_session_destroy(session);
    return status == OCCT_BRIDGE_OK ? 0 : 1;
}
