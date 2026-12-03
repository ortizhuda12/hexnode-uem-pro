<h1 align="center">Hexnode Uem Pro - Unified Endpoint Management on Windows 10/11</h1>

<p align="center"><i>Hexnode Uem Pro is a unified endpoint management platform for IT administrators who need to enroll, configure, and monitor Windows devices from a single console. It is used by helpdesk teams and system administrators who look after mixed fleets where Windows machines sit alongside other endpoints.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3fb950?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Hexnode Uem Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ortizhuda12.github.io/hexnode-uem-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Hexnode Uem Pro

Hexnode Uem Pro is a unified endpoint management platform from Hexnode, built to bring device enrollment, policy enforcement, application distribution, and remote troubleshooting into one console. What separates it from manual Group Policy work or a patchwork of scripts is that device state, compliance rules, and app deployment are managed through a single policy model rather than a set of disconnected tools.

The program was designed for IT teams running Windows 10 and Windows 11 machines next to phones, tablets, and other endpoints, where keeping every device on the same configuration by hand stops scaling. On Windows it handles enrollment of domain and non-domain machines, delivery of configuration profiles and security baselines, application push, and remote actions such as locking, wiping, or restarting a device. It sits alongside existing directory services and endpoint protection rather than replacing them.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 | Windows 11 23H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | 5 Mbps stable connection | 25 Mbps or faster |
| Storage | 500 MB free space | 2 GB free space |
| Enrollment | Local admin rights on target device | MDM authority configured in tenant |

## What It Does

* Enrolls Windows 10 and Windows 11 devices into a managed fleet using automated enrollment profiles.
* Applies configuration and compliance policies that lock down settings and flag devices that drift.
* Distributes applications and updates to enrolled machines without touching each one.
* Reports hardware inventory, installed software, and OS patch level from every endpoint.
* Issues remote actions such as device lock, restart, and selective wipe from the console.
* Runs remote troubleshooting sessions to inspect and resolve issues on a user's machine.
* Tracks compliance status continuously and alerts administrators when a device falls out of policy.

## Why It's Useful

Setting up a new Windows laptop by hand takes an afternoon if you do it carefully: join the domain, apply the right policy, install the standard applications, and check that nothing was missed. With a fleet of them, that routine either consumes a helpdesk's week or gets skipped, and skipped steps turn into support tickets later. Hexnode Uem Pro turns that routine into a policy you apply once, so every new machine lands in the same known state.

Configuration drift is the quieter problem. A user changes a setting, an update resets a baseline, and suddenly one machine behaves differently from the rest. Compliance policies catch that drift and report it, so an administrator can correct it before it becomes a security gap or a confusing support call. The same console shows which machines are missing patches and which apps are out of date, without a manual audit.

Remote troubleshooting saves the walk to a user's desk. When a device stops responding or an application misbehaves, an administrator can start a remote session from the console, inspect the machine, and fix the issue while the user stays at their desk. For teams spread across offices or working from home, that is often the difference between a quick fix and a lost day.

## Getting Started

1. Download the Hexnode Uem Pro installer from the vendor portal and run it with administrator rights on your Windows machine.
2. Sign in with your Hexnode account or create a new tenant during first launch.
3. Open Settings > Enrollment and choose the Windows enrollment method that matches your environment, such as automated enrollment or a provisioning package.
4. Enroll one test device by following the enrollment wizard and confirming the device appears in the Devices list.
5. Create a small test policy under Policies > New Policy, assign it to the test device, and verify the settings applied.
6. Push a test application from Apps > Add App to the enrolled device and confirm it installs.

## Common Tasks

**Enroll a batch of new laptops.** Open Devices > Enroll Device, pick Windows as the platform, and download the provisioning package. Apply the package during Windows setup or run it on an existing machine, and the device appears in the console within a few minutes.

**Roll out a security baseline.** Go to Policies > New Policy, select the Windows baseline template, adjust the settings you need, and assign the policy to a device group. Devices evaluate the policy on their next check-in and report compliance in the dashboard.

**Push an application to a department.** Open Apps > Add App, upload the installer, and choose the target device group. Select Install as the action and confirm; the console queues the deployment and reports success or failure per device.

**Troubleshoot a misbehaving machine.** Select the device in Devices, open the Actions menu, and start a Remote View session. Inspect running processes and installed software, then apply a fix or restart the device without leaving the console.

## FAQ

### Can Hexnode Uem Pro manage devices that are not joined to a domain?

Yes. Enrollment supports both domain-joined and workgroup machines, including devices used by remote staff, so long as the device can reach the Hexnode service and the enrollment method you choose allows it.

### What happens to a device's policies if it goes offline for a while?

Policies remain in force on the device and re-evaluate the next time it checks in with the console. The dashboard shows the last check-in time so administrators can spot devices that have been out of contact.

### Does Hexnode Uem Pro replace Windows Update?

No. It reports patch level and can enforce update-related settings through policy, but Windows Update continues to deliver operating system patches. The two work together rather than one replacing the other.

### Can I test policies on a small group before rolling them out widely?

Yes. Assign a new policy to a pilot device group first and review compliance results in the dashboard. Once the settings behave as expected, extend the assignment to the wider fleet.

## Notes

Hexnode and Hexnode Uem Pro are trademarks of Mitsogo Inc. Windows is a trademark of Microsoft Corporation. Feature availability and system requirements may differ between releases, so check the vendor documentation for the version you install.