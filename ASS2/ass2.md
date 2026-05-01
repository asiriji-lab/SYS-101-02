Unlimited Attempts Allowed
Bare Metal Kernel
In this assignment, we'll walk through an implementation of a Linux-compatible kernel - MOSS: CMKL-Courses/moss-kernel: Rust Linux-compatible kernelLinks to an external site..

Starter code
You can fork or start with the current version of MOSS kernel code: CMKL-Courses/moss-kernel: Rust Linux-compatible kernelLinks to an external site.. The current implementation targets Arm 64-bit architecture. However, it should be runnable on any laptop / desktop using QEMULinks to an external site. (qemu-system-aarch64) which is available on most platform.

Tasks
Level 1: Virtual Machine (20 points)

Our first task is getting MOSS kernel running on your system. The current repository utilizes 'justLinks to an external site.' command runner & cargo build system.

Assuming we have all the required dependencies (Arm GNU Toolchain, QEMU, jq, wget, e2fsprogs);
make sure that all your submitted code can run and spawn QEMU process properly after typing 'just run'.

This should put you in a simple root prompt on BusyBox "/bin/ash" shell.

Level 2: Process Scheduler (30 points)

The existing kernel implements Earliest Eligible Virtual Deadline First scheduling (EEVDF; in src/sched/sched_task.rs). This is supposed to be an improvement from earlier algorithms (RR, CFS, MLFQ). But somehow you are not convinced ... implement a variation of round-robin scheduler which doesn't take into account of any previous runtime/or lag information but guarantee that all tasks will be executed.

Compare the waiting time & completion time for the same set of tasks scheduled with EEVDF and RR to get your conclusion.

Level 3: Syslog System call (20 points)

You may have noticed that the "dmesg" command cause kernel panics due to missing implementation of system call 0x74 syslog call (check out the current Linux implementation here: Linux syscall table: latest, ARM 64-bit, AArch64 ABI (64-bit)Links to an external site.). Modify the kernel so the call just prints out the number of the previous system call to the kernel.

Explain how you implement the system call.

Level 4: Working with Allocator (30 points)

The kernel came equipped with SLAB and Buddy allocator (libkernel/memory/allocators) similar to what exists in Linux kernel and a small bump allocator for early boot phase (smalloc.rs). Each allocator has their own usage & perks. You can work with any of available allocators for this task.

Modify the implementation of syslog system call in Level 2 so the "dmesg" command then prints out the history of system calls made to the kernel. Note that you also have to store the information about the system callsLinks to an external site. made to the kernel to its ringbufferLinks to an external site.. You also need to manage the ring buffer so that old messages are automatically removed from the buffer to free up spaces for new messages.

Extra Credits: Integration + Improvements. (10 points)

If you have some time to explore; try out any of these tasks:

Instead of relying on BusyBox default "ash" shell; replace the initial command with kernel with your shell implementation.
Actual GNU/Linux systems do not start with the shell. Instead, it has the initial process or "systemdLinks to an external site." to keep the system running and manage background services, even if the shell crashes/exits. Integrate the kernel with your own systemd implementation so it keeps respawning your shell if it crashes and doesn't cause kernel panic.
See the remarks on kernel development, pick your own improvement to any of the project (or even the Linux kernel itself) and send us the pull request!
Submissions
- Submit your project source code (Justfile included) as zip file (just the source please, no compiled binaries); include a (private) GitHub repository link, sharable to the TA.
- A screenshot of your running kernel result for each level
- A short write-up: Explain the reasoning and design decision for your implementation for each level. We are more interested in why you are doing what your solution proposes. Avoid AI-generated babbling as we are only looking for concise explanation of your code & relevant discussions for each level.

Alternative Tasks
If you prefer another challenge, please discuss with the TA and instructor for an alternative project or real-world tasks which demonstrates similar skillsets. We'll be open to any low-level or kernel-related implementation involving memory management, interrupts & I/O, event-driven / programmable control flow (e.g. building a driver moduleLinks to an external site. for Linux kernel, embedded systemLinks to an external site. applications, interacting with hardware /accelerator deviceLinks to an external site.)

Remarks on Kernel Development
While Linux is still the bread & butter of today's cloud servers and other production deployments, there were several rust-based kernel projects coming up just in the past year.

The original moss project is still in an early phase; its small size is suitable for a learning-oriented kernel. The project is among the first kernel to be implemented on async-rust to lean on the compiler to eliminate a common class of kernel deadlocks. It is still an active project and lacks many features so you may want to contribute to the upstream development if you are interested (hexagonal-sun/moss-kernel: Rust Linux-compatible kernelLinks to an external site.).

Another notable development is Asterinas; which aims to be a high-performance production-grade Linux alternative. It also has unique framekernel design attempted to strike a balance between memory safety and efficient communications for function calls & shared memories: asterinas/asterinas: Asterinas aims to be a production-grade Linux alternative—memory safe, high-performance, and more.Links to an external site.

MOSS kernel (assignment repo)

https://github.com/cmkl-courses/moss-kernel

QEMU homepage

https://www.qemu.org/

just command runner

https://github.com/casey/just

Linux syscall table (AArch64 64‑bit)

https://syscalls.mebeim.net/?table=arm64/64/aarch64/latest

Location of syscall code in MOSS (example URL pattern)

Example: https://github.com/CMKL-Courses/moss-kernel/blob/9b3fbc852927e37f7960d250a3117dabb905762d/src/arch/arm64/exceptions/syscall.rs#L99

Ring buffer / kernel logging documentation (Red Hat)

https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/8/html/managing_monitoring_and_updating_the_kernel/getting-started-with-kernel-logging_managing-monitoring-and-updating-the-kernel

Rust‑for‑Linux NVMe driver (driver module example)

https://rust-for-linux.com/nvme-driver

Rust embedded book (embedded systems)

https://docs.rust-embedded.org/book/start/hardware.html

Rust‑CUDA (accelerator device example)

https://github.com/Rust-GPU/Rust-CUDA

Original MOSS kernel (upstream)

https://github.com/hexagonal-sun/moss-kernel

Asterinas OS kernel

https://github.com/asterinas/asterinas