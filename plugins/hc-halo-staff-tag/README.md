# Staff Tag (hc-halo-staff-tag)

HaloCord's StaffTag on Sunbird. In the open server, its owner, anyone holding Administrator and
anyone holding a permission to moderate or manage get a crown after their name on messages and in
the member list, in their role colour (each part, the crown and the labels are settings). Roles come
from what Discord already keeps for the server, so nothing is asked of Discord; someone whose roles
aren't known yet gets no mark. Use it or More User Tags, not both.

`current_place()` names no server on desktop Sunbird (its `Platform::here` fills only the
channel), so the plugin finds the open server from the channel's row in Phoenix's cache (its key is
`<server id, 20 digits>:<channel id, 20 digits>`).

## Sunbird builds and what is proven

Works on stock Sunbird. Seen working on Sunbird 0.8.1 with Discord Phoenix
2.0.100825 on Linux: in an open server it found the roles and members Phoenix keeps and marked the
staff among them.

## Tests

`rustc --edition 2024 --test plugins/hc-halo-staff-tag/src/logic.rs --crate-name hc_halo_staff_tag --out-dir target/logic && target/logic/hc_halo_staff_tag`
