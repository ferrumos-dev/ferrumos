**Benjamin:**

* Integrate the bootloader and the keyboard/VGA drivers into the main branch.
* Unify the commands to build and run under QEMU.
* Add usable boot logs.
* Review and document the main `unsafe` blocks.

**Mathias:**

* Integrate and check paging, the allocator and interrupts.
* Stabilize the Round Robin scheduler with several simple tasks.
* Expose memory and scheduler information to the other modules.
* Add a few automated kernel tests to the CI.

**Elias:**

* Improve the shell parser and the handling of invalid input.
* Finish the `help`, `version`, `clear`, `mem` and `tasks` commands.
* Define a clear API between the kernel and the shell.
* Update the README and the user documentation.

**Rayan:**

* Display the list and state of the tasks provided by the scheduler.
* Add simple statistics: uptime, memory and context switches.
* Create a text monitoring view reachable from the shell.
* Prepare a metrics format that the optimization AI can reuse later.
