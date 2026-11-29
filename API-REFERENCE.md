# QNX 8.0 IPC & Resource Manager API Reference

This document collects verbatim C signatures, headers, parameters, return values, and error codes from the official **QNX SDP 8.0 C Library Reference** (`qnx.com/developers/docs/8.0`). All entries below were verified directly against the referenced documentation pages.

> **Note on `_r` variants:** QNX kernel calls in `<sys/neutrino.h>` come in two forms: the standard form (returns `-1` and sets `errno` on error) and the `_r` form (returns the negative of an `errno` value—or, where noted in the docs, a positive/non-`errno` error—without modifying `errno`). Pay close attention to the exact return semantics of each `_r` function.
>
> **Which bindings we use:** Section 1 functions are already declared by the `libc` crate (0.2.191, `target_os = "qnx"`); this crate calls those. Section 2 (resource-manager) APIs are not in `libc`; this crate generates bindings for them with `bindgen` from the SDP 8.0 headers and commits the output with layout tests.
>
> **Note on `lib_ref` vs `sys/iofunc.h`:** All functions below live in `libc` (linked automatically by `qcc`, or via `-l c`). For resource manager headers, `<sys/iofunc.h>` **must** be included before `<sys/resmgr.h>` so that `RESMGR_HANDLE_T` and `RESMGR_OCB_T` are defined properly.

---

## 1. Message Passing (`<sys/neutrino.h>`)

### `ChannelCreate()` / `ChannelCreate_r()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/c/channelcreate.html
- **Library:** `libc`

```c
#include <sys/neutrino.h>

int ChannelCreate( unsigned flags );

int ChannelCreate_r( unsigned flags );

int ChannelCreatePulsePool( unsigned flags,
                            struct nto_channel_config  const* config );
```

- **Parameters:**
  - `flags`: Combination of channel flags: `_NTO_CHF_COID_DISCONNECT`, `_NTO_CHF_DISCONNECT`, `_NTO_CHF_FIXED_PRIORITY`, `_NTO_CHF_INHERIT_RUNMASK`, `_NTO_CHF_PRIVATE`, `_NTO_CHF_PULSE_POOL`, `_NTO_CHF_THREAD_DEATH`, `_NTO_CHF_UNBLOCK`.
  - `config` (`ChannelCreatePulsePool()` only): Pointer to `struct nto_channel_config` specifying private pulse pool attributes.
- **Returns:**
  - On success: Channel ID (`chid`) of the newly created channel (non-negative `int`).
  - On error: `ChannelCreate()` returns `-1` and sets `errno`. `ChannelCreate_r()` returns the negative of a value from Errors and does not set `errno`.
- **Errors:**
  - `EAGAIN`: Cannot allocate a new kernel channel object, exceeded maximum allowed channels, or exceeded `RLIMIT_CHANNELS_NP`.
  - `EINVAL`: An argument was invalid.
  - `ENOMEM`: Not enough memory to create the pulse pool.
  - `EOVERFLOW`: (`ChannelCreatePulsePool()` only) Arithmetic overflow because `num_pulses` was too large.
  - `EPERM`: Tried to create a public channel without required `procmgr_ability()` permission.
  - `ENOTSUP`: Unsupported channel flag requested.

---

### `ConnectAttach()` / `ConnectAttach_r()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/c/connectattach.html
- **Library:** `libc`

```c
#include <sys/neutrino.h>

int ConnectAttach( uint32_t reserved,
                   pid_t pid,
                   int chid,
                   unsigned index,
                   int flags );

int ConnectAttach_r( uint32_t reserved,
                     pid_t pid,
                     int chid,
                     unsigned index,
                     int flags );
```

- **Parameters:**
  - `reserved`: Must be set to `0` (in QNX 8.0, connections are strictly local; there is no `nd` node descriptor parameter).
  - `pid`: Process ID of the channel owner (`0` assumes the calling process).
  - `chid`: Channel ID returned by `ChannelCreate()`.
  - `index`: Lowest acceptable connection ID (if `_NTO_SIDE_CHANNEL` is not set), or `_NTO_SIDE_CHANNEL` to allocate from the side-channel space (recommended).
  - `flags`: Bitwise OR of `0` or more of `_NTO_COF_CLOEXEC`, `_NTO_COF_NOEVENT`.
- **Returns:**
  - On success: A connection ID (`coid`).
  - On error: `ConnectAttach()` returns `-1` and sets `errno`. `ConnectAttach_r()` returns the negative of a value from Errors and does not set `errno`.
- **Errors:**
  - `EAGAIN`: Insufficient resources.
  - `EINVAL`: `index` outside valid connection ID range (non-side-channel only), or invalid `flags` combination.
  - `EMFILE`: No unused file descriptors, connection count >= `RLIMIT_NOCONN_NP`, no fd >= `index`, or (non-side-channel) no acceptable ID < `RLIMIT_NOFILE`.
  - `ENXIO`: Process `pid` is no longer valid (going away, core dumped, or zombie).
  - `EPERM`: Channel marked `_NTO_CHF_PRIVATE` or caller lacks `PROCMGR_AID_CHANNEL_CONNECT`.
  - `ESRCH`: Process `pid` or channel `chid` does not exist.

---

### `MsgSend()` / `MsgSend_r()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/m/msgsend.html
- **Library:** `libc`

```c
#include <sys/neutrino.h>

long MsgSend( int coid,
              const void* smsg,
              size_t sbytes,
              void* rmsg,
              size_t rbytes );

long MsgSend_r( int coid,
                const void* smsg,
                size_t sbytes,
                void* rmsg,
                size_t rbytes );
```

- **Parameters:**
  - `coid`: Connection ID returned by `ConnectAttach()` (or `name_open()` / `open()`).
  - `smsg`: Pointer to send buffer.
  - `sbytes`: Number of bytes to send (must not exceed `SSIZE_MAX`, else `EOVERFLOW`).
  - `rmsg`: Pointer to reply buffer.
  - `rbytes`: Size of reply buffer in bytes (must not exceed `SSIZE_MAX`, else `EOVERFLOW`).
- **Returns:**
  - On success: The `status` value passed to `MsgReply*()` by the server.
  - On error (or server `MsgError()`):
    - `MsgSend()` returns `-1` and sets `errno` (either to a kernel error or the value passed to `MsgError()`).
    - `MsgSend_r()` returns the negative of the error value (or the negative of the value passed to `MsgError()`) and does not set `errno`.
- **Errors:**
  - `EBADF`: `coid` is no longer connected to a channel or does not exist.
  - `EFAULT`: Fault accessing provided buffers (send or reply).
  - `EINTR`: Interrupted by a signal.
  - `EOVERFLOW`: `sbytes` or `rbytes` > `SSIZE_MAX`.
  - `ESRCH`: Server died while calling thread was SEND-blocked or REPLY-blocked.
  - `ESRVRFAULT`: Fault in server's address space accessing server message buffers.
  - `ETIMEDOUT`: Kernel timeout (`TimerTimeout()`) unblocked the call.
  - *(Plus any custom error code passed by the server via `MsgError()`.)*

---

### `MsgReceive()` / `MsgReceive_r()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/m/msgreceive.html
- **Library:** `libc`

```c
#include <sys/neutrino.h>

rcvid_t MsgReceive( int chid,
                    void * msg,
                    size_t bytes,
                    struct _msg_info * info );

rcvid_t MsgReceive_r( int chid,
                      void * msg,
                      size_t bytes,
                      struct _msg_info * info );
```

- **Parameters:**
  - `chid`: Channel ID from `ChannelCreate()`, or `-1` to dissociate the thread from the last channel it received on.
  - `msg`: Pointer to receive buffer (must be at least `sizeof(struct _pulse)` to receive pulses safely).
  - `bytes`: Size of `msg` buffer (must not exceed `SSIZE_MAX`).
  - `info`: `NULL`, or pointer to `struct _msg_info` for message/sender metadata (not updated when a pulse is received).
- **Returns:**
  - `> 0`: A message was received; return value is a `rcvid_t` (sender is now REPLY-blocked).
  - `0` (`EOK`): A pulse (`struct _pulse`) was received (do not reply to a pulse).
  - On error: `MsgReceive()` returns `-1` and sets `errno`. `MsgReceive_r()` returns the negative of an error from Errors and does not set `errno`.
- **Errors:**
  - `EFAULT`: Fault accessing buffers, or pulse arrived when receive buffer < `sizeof(struct _pulse)` (pulse is lost).
  - `EINTR`: Interrupted by a signal.
  - `ESRCH`: Channel `chid` does not exist.
  - `ETIMEDOUT`: Kernel timeout (`TimerTimeout()`) unblocked the call.

---

### `MsgReply()` / `MsgReply_r()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/m/msgreply.html
- **Library:** `libc`

```c
#include <sys/neutrino.h>

int MsgReply( rcvid_t rcvid,
              long status,
              const void* msg,
              size_t bytes );

int MsgReply_r( rcvid_t rcvid,
                long status,
                const void* msg,
                size_t bytes );
```

- **Parameters:**
  - `rcvid`: Receive ID returned by `MsgReceive*()`.
  - `status`: Status value returned by the client's `MsgSend*()` call (do not pass a negative value if clients may use `MsgSend*_r()`; use `MsgError()` for errors).
  - `msg`: Pointer to reply message buffer.
  - `bytes`: Size of reply message in bytes (must not exceed `SSIZE_MAX`).
- **Returns:**
  - On success: `EOK` (`0`).
  - On error: `MsgReply()` returns `-1` and sets `errno`. `MsgReply_r()` returns the negative of an error from Errors and does not set `errno`.
- **Errors:**
  - `EFAULT`: Fault in sender's address space accessing sender's return buffers.
  - `ESRCH`: Thread `rcvid` does not exist, is no longer REPLY-blocked on the channel, or connection was detached.
  - `ESRVRFAULT`: Fault accessing the server's reply buffer.

---

### `MsgError()` / `MsgError_r()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/m/msgerror.html
- **Library:** `libc`

```c
#include <sys/neutrino.h>

int MsgError( rcvid_t rcvid,
              int error );

int MsgError_r( rcvid_t rcvid,
                int error );
```

- **Parameters:**
  - `rcvid`: Receive ID returned by `MsgReceive*()`.
  - `error`: `-1` (only when handling an unblock pulse), `ERESTART`, `EOK`, or the `errno` error code to deliver to the client.
- **Returns:**
  - `MsgError()`: Returns `-1` and sets `errno` on error; any other value indicates success.
  - `MsgError_r()`: Returns `EOK` on success (does not set `errno`); on error, docs state it "may return any value from the Errors section" (note: unlike `MsgReply_r()`, the QNX 8.0 doc page does not explicitly say "negative of", so verify against headers if using `_r`).
- **Errors:**
  - `ESRCH`: Thread `rcvid` does not exist.
  - `ETIMEDOUT`: Kernel timeout (`TimerTimeout()`) unblocked the call.

---

### `ChannelDestroy()` / `ChannelDestroy_r()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/c/channeldestroy.html
- **Library:** `libc`

```c
#include <sys/neutrino.h>

int ChannelDestroy( int chid );

int ChannelDestroy_r( int chid );
```

- **Parameters:**
  - `chid`: Channel ID returned by `ChannelCreate()`.
- **Returns:**
  - `ChannelDestroy()`: Returns `-1` and sets `errno` on error; any other value indicates success.
  - `ChannelDestroy_r()`: Returns `EOK` on success (does not set `errno`); on error, returns a value from Errors (note: docs say "may return any value in the Errors section").
- **Errors:**
  - `EINVAL`: Channel `chid` does not exist.

---

### `ConnectDetach()` / `ConnectDetach_r()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/c/connectdetach.html
- **Library:** `libc`

```c
#include <sys/neutrino.h>

int ConnectDetach( int coid );

int ConnectDetach_r( int coid );
```

- **Parameters:**
  - `coid`: Connection ID to break.
- **Returns:**
  - `ConnectDetach()`: Returns `-1` and sets `errno` on error; any other value indicates success.
  - `ConnectDetach_r()`: Returns `EOK` on success (does not set `errno`); on error, returns a value from Errors.
- **Errors:**
  - `EINVAL`: Connection `coid` does not exist.
  - `EPERM`: Process is not allowed to detach `SYSMGR_COID`.

---

## 2. Resource Manager Framework (`<sys/iofunc.h>`, `<sys/resmgr.h>`, `<sys/dispatch.h>`)

### `dispatch_create()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/d/dispatch_create.html
- **Library:** `libc`

```c
#include <sys/iofunc.h>
#include <sys/dispatch.h>

dispatch_t *dispatch_create( void );
```

- **Parameters:** None (equivalent to `dispatch_create_channel(-1, 0)`).
- **Returns:** Opaque `dispatch_t *` handle on success, or `NULL` on error (`errno` is set).
- **Errors:**
  - `EAGAIN`: Cannot allocate kernel channel object, exceeded max channels, or exceeded `RLIMIT_CHANNELS_NP`.
  - `ENOMEM`: Insufficient memory to allocate context.
  - `EPERM`: Process lacks `PROCMGR_AID_PUBLIC_CHANNEL` ability.

---

### `dispatch_context_alloc()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/d/dispatch_context_alloc.html
- **Library:** `libc`

```c
#include <sys/iofunc.h>
#include <sys/dispatch.h>

dispatch_context_t* dispatch_context_alloc( dispatch_t * dpp );
```

- **Parameters:**
  - `dpp`: Dispatch handle created by `dispatch_create()`. Must have at least one attachment (`resmgr_attach()`, `message_attach()`, `pulse_attach()`, or `select_attach()`) before calling `dispatch_context_alloc()`.
- **Returns:** Pointer to `dispatch_context_t` (a union of `resmgr_context_t`, `message_context_t`, `select_context_t`, etc.) on success, or `NULL` on error (`errno` is set). Each worker thread in a multithreaded resource manager needs its own `dispatch_context_t *`.
- **Errors:**
  - `EINVAL`: No events were attached to `dpp`.
  - `ENOMEM`: Insufficient memory to allocate context.

---

### `resmgr_attach()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/r/resmgr_attach.html
- **Library:** `libc`

```c
#include <sys/iofunc.h>
#include <sys/resmgr.h>
#include <sys/dispatch.h>

int resmgr_attach (
       dispatch_t *dpp,
       resmgr_attr_t *attr,
       const char *path, 
       enum _file_type file_type,
       unsigned flags, 
       const resmgr_connect_funcs_t *connect_funcs,
       const resmgr_io_funcs_t *io_funcs,
       RESMGR_HANDLE_T *handle );
```

> Include `<sys/iofunc.h>` before `<sys/resmgr.h>` to define `RESMGR_HANDLE_T`.

- **Parameters:**
  - `dpp`: Dispatch handle from `dispatch_create()`.
  - `attr`: Pointer to `resmgr_attr_t`, or `NULL` for defaults.
  - `path`: Pathname to register in the pathname space, or `NULL`.
  - `file_type`: File type (usually `_FTYPE_ANY`).
  - `flags`: Pathname resolution flags (`_RESMGR_FLAG_AFTER`, `_RESMGR_FLAG_BEFORE`, `_RESMGR_FLAG_DETACH_CTP`, `_RESMGR_FLAG_DIR`, `_RESMGR_FLAG_FTYPEALL`, `_RESMGR_FLAG_FTYPEONLY`, `_RESMGR_FLAG_OPAQUE`, `_RESMGR_FLAG_SELF`).
  - `connect_funcs`: Pointer to `resmgr_connect_funcs_t` (library stores this pointer; must outlive attachment).
  - `io_funcs`: Pointer to `resmgr_io_funcs_t` (library stores this pointer; must outlive attachment).
  - `handle`: Pointer to `iofunc_attr_t` (or extended struct starting with `iofunc_attr_t`); library stores this pointer.
- **Returns:** Unique link ID (`int`) on success, or `-1` on failure (`errno` is set).
- **Errors:**
  - `EACCES`: Security policies are in use and no rule permits the path.
  - `EBUSY`: Internal resource unavailable.
  - `EINVAL`: Called after `dispatch_context_alloc()` with larger max message size or parts; `pulse_attach()` already registered `_PULSE_CODE_UNBLOCK` or `_PULSE_CODE_DISCONNECT` on `dpp`; `DISPATCH_FLAG_NOLOCK` already initialized with `dispatch_context_alloc()`; or `attr.nparts_max` > `524288`.
  - `ENOMEM`: Insufficient free memory.
  - `ENOTDIR`: A component of `path` is not a directory.
  - `EPERM`: Process lacks `PROCMGR_AID_PATHSPACE` ability.

---

### `resmgr_io_funcs_t` (I/O Function Table)

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/r/resmgr_io_funcs_t.html
- **Library:** `libc`

The table of I/O handler pointers (`read`, `write`, `stat`, `lseek`, `devctl`, `read64`, `write64`, …), each called with the resource-manager context, the message and the OCB; see the doc URL above for the full definition, or `<sys/resmgr.h>` in your SDP.

> **Note:** There is no `resmgr_io_funcs()` function; `resmgr_io_funcs_t` is the struct type populated by `iofunc_func_init()`. Note also that in `resmgr_io_funcs_t`, the field names are `read` / `write` (and `read64` / `write64`), whereas some older examples in QNX docs show `io_read` (which may be a macro/legacy alias or doc typo—verify `<sys/resmgr.h>` in the SDP before binding).

---

### `iofunc_attr_init()` / `iofunc_attr_init_sized()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/i/iofunc_attr_init.html
- **Library:** `libc`

```c
#include <sys/iofunc.h>

void iofunc_attr_init_sized ( iofunc_attr_t *attr,
                              mode_t mode,
                              iofunc_attr_t *dattr,
                              struct _client_info *info,
                              size_t size );

#define iofunc_attr_init(attr, mode, dattr, info) ...
```

> **Bindgen / FFI note:** `iofunc_attr_init` is a C preprocessor `#define` macro wrapping `iofunc_attr_init_sized(..., sizeof(iofunc_attr_t))`. Rust FFI must bind `iofunc_attr_init_sized` directly and pass `core::mem::size_of::<iofunc_attr_t>()` from Rust.

- **Parameters:**
  - `attr`: Pointer to `iofunc_attr_t` to initialize.
  - `mode`: File type and permission bits (e.g., `S_IFNAM | 0666`, `S_IFCHR | 0666`).
  - `dattr`: `NULL`, or pointer to parent/default `iofunc_attr_t`.
  - `info`: `NULL`, or pointer to `struct _client_info` (for UID/GID).
  - `size` (`iofunc_attr_init_sized()` only): `sizeof(iofunc_attr_t)`.
- **Returns:** `void` (no errors).

---

### `iofunc_func_init()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/i/iofunc_func_init.html
- **Library:** `libc`

```c
#include <sys/iofunc.h>

void iofunc_func_init(
         unsigned nconnect,
         resmgr_connect_funcs_t *connect,
         unsigned nio,
         resmgr_io_funcs_t *io );
```

- **Parameters:**
  - `nconnect`: Number of entries to fill in `connect` (typically `_RESMGR_CONNECT_NFUNCS`).
  - `connect`: `NULL`, or pointer to `resmgr_connect_funcs_t`.
  - `nio`: Number of entries to fill in `io` (typically `_RESMGR_IO_NFUNCS`).
  - `io`: `NULL`, or pointer to `resmgr_io_funcs_t`.
- **Returns:** `void` (no errors).

---

### `dispatch_block()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/d/dispatch_block.html
- **Library:** `libc`

```c
#include <sys/iofunc.h>
#include <sys/dispatch.h>

dispatch_context_t* dispatch_block( dispatch_context_t * ctp );
```

- **Parameters:**
  - `ctp`: Pointer to `dispatch_context_t` allocated by `dispatch_context_alloc()`.
- **Returns:**
  - On success: The `ctp` pointer passed in (on timeout, `ctp->message_context.rcvid == -1`).
  - On error: `NULL` (`errno` is set; original `ctp` remains valid).
- **Errors:**
  - `EFAULT`: Fault accessing buffers.
  - `EINTR`: Interrupted by a signal.
  - `EINVAL`: Invalid arguments passed to `dispatch_block()`.
  - *(Also any errors returned by `MsgReceive()`.)*

---

### `dispatch_handler()`

- **Doc URL:** https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/d/dispatch_handler.html
- **Library:** `libc`

```c
#include <sys/iofunc.h>
#include <sys/dispatch.h>

int dispatch_handler( dispatch_context_t * ctp );
```

- **Parameters:**
  - `ctp`: Pointer to `dispatch_context_t` allocated by `dispatch_context_alloc()`.
- **Returns:**
  - `0`: Success.
  - `-1`: `ctp` was `NULL`, `rcvid == -1` with no timeout handler, message < 2 bytes (`MsgError()` sends `EINVAL`), no matching handler (`MsgError()` sends `ENOSYS`), or handler indicated a problem.

---

### `io_read` / `io_write` Handler Shapes

From `resmgr_io_funcs_t` (`https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/r/resmgr_io_funcs_t.html`), `iofunc_read_default()` (`https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/i/iofunc_read_default.html`), and `iofunc_write_default()` (`https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/i/iofunc_write_default.html`):

```c
#include <sys/iofunc.h>

int iofunc_read_default( resmgr_context_t *ctp,
                         io_read_t *msg,
                         iofunc_ocb_t *ocb );

int iofunc_write_default( resmgr_context_t* ctp,
                          io_write_t* msg,
                          iofunc_ocb_t* ocb );
```

In `resmgr_io_funcs_t`, the callback slots use `RESMGR_OCB_T *ocb` (which defaults to `iofunc_ocb_t` when `<sys/iofunc.h>` is included before `<sys/resmgr.h>`):

```c
int (*read)  (resmgr_context_t *ctp, io_read_t *msg, RESMGR_OCB_T *ocb);
int (*write) (resmgr_context_t *ctp, io_write_t *msg, RESMGR_OCB_T *ocb);
```

- **Handler return convention:**
  - Return `EOK` (`0`) when the handler has already replied to the client (or `_RESMGR_NOREPLY` if replying asynchronously later—verify exact constant in `<sys/resmgr.h>`), or return a positive `errno` value (e.g., `EBADF`, `EINVAL`, `ENOSYS`) to have the dispatch/resmgr layer call `MsgError(ctp->rcvid, status)` on your behalf.
  - `iofunc_read_default()` returns `EOK`, `ENOSYS` (invalid extended type), or errors from `iofunc_read_verify()`.
  - `iofunc_write_default()` returns `EOK`, `EBADF` (no write access), or `EINVAL` (unknown `xtype`).

---

## 3. Items Flagged for On-Header Verification

Before writing FFI bindings against QNX SDP 8.0 headers, verify the following directly in `$QNX_TARGET/usr/include/sys/{neutrino,iofunc,resmgr,dispatch}.h`:

1. Exact field layout and size of `iofunc_attr_t`, `iofunc_ocb_t`, `resmgr_attr_t`, `resmgr_context_t`, `dispatch_context_t`, `io_read_t`, and `io_write_t` (use `bindgen` against SDP 8.0 headers rather than hand-translating structs).
2. Exact values of `_RESMGR_CONNECT_NFUNCS`, `_RESMGR_IO_NFUNCS`, `_NTO_SIDE_CHANNEL`, `_RESMGR_NOREPLY`, and `_FTYPE_ANY`.
3. The width of `rcvid_t` on QNX 8.0 (`libc` currently declares receive IDs as `c_int`).
4. Whether `MsgError_r()` and `ChannelDestroy_r()` return `-errno` or `+errno` on QNX 8.0 (their doc pages say "any value from the Errors section" without the "negative of" phrasing used by `MsgSend_r()` / `MsgReply_r()`).
