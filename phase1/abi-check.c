/* Ground truth for the Rust FFI: sizes/offsets from SDP 8.0 headers and the
 * sign convention of _r error returns, measured on the target. */
#include <sys/neutrino.h>
#include <stddef.h>
#include <stdio.h>
#include <errno.h>

int main(void) {
    printf("sizeof(rcvid_t)            = %zu\n", sizeof(rcvid_t));
    printf("sizeof(struct _msg_info64) = %zu (pid@%zu priority@%zu msglen@%zu srcmsglen@%zu type_id@%zu)\n",
           sizeof(struct _msg_info64), offsetof(struct _msg_info64, pid), offsetof(struct _msg_info64, priority),
           offsetof(struct _msg_info64, msglen), offsetof(struct _msg_info64, srcmsglen), offsetof(struct _msg_info64, type_id));
    printf("sizeof(struct _pulse)      = %zu (code@%zu value@%zu scoid@%zu)\n",
           sizeof(struct _pulse), offsetof(struct _pulse, code), offsetof(struct _pulse, value), offsetof(struct _pulse, scoid));
    printf("errno: ESRCH=%d EINVAL=%d EIO=%d ENOSYS=%d EFAULT=%d\n", ESRCH, EINVAL, EIO, ENOSYS, EFAULT);
    printf("MsgError_r(bogus rcvid)    = %d\n", MsgError_r((rcvid_t)0x7fff1234, EIO));
    printf("MsgReply_r(bogus rcvid)    = %d\n", MsgReply_r((rcvid_t)0x7fff1234, 0, NULL, 0));
    printf("ChannelDestroy_r(9999)     = %d\n", ChannelDestroy_r(9999));
    printf("ConnectDetach_r(9999)      = %d\n", ConnectDetach_r(9999));
    printf("ConnectAttach_r(bad chid)  = %d\n", ConnectAttach_r(0, 0, 9999, _NTO_SIDE_CHANNEL, 0));
    return 0;
}
