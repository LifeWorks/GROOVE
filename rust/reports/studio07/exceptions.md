# Exceptions observed during development and qualification

[Job index](jobs.tsv) · [Scheduler and process logs](jobs/) · [Issue resolutions](../../ISSUE_RESOLUTION_AUDIT.md) · [Platform distinctions](../../NATIVE_STUDIO_PLATFORM_MATRIX.md)

Every nonzero PBS exit from the 0.7 development and qualification jobs
is accounted for below. The separate negative controls are intentional
experiments inside passing jobs. The codes in the scheduler files record
the original outcomes.

| PBS | Observation | Disposition |
|---|---|---|
| [378723](jobs/378723.log.txt), [378724](jobs/378724.log.txt) | Initial egui identifier and dropped-file APIs failed to build. Both submissions used the same initial revision after a local formatting check stopped its replacement. | [Editor history](editor/), corrected build in 378725. |
| [378725](jobs/378725.log.txt) | Enter did not save the suggested name. Console contrast and glyphs were also wrong. | #686–688, checked copy and theme evidence in [378727](editor/). |
| [378732](jobs/378732.log.txt), [378733](jobs/378733.log.txt), [378734](jobs/378734.log.txt), [378740](jobs/378740.log.txt) | Picker focus, extra text on Alt, staged name conflict and wrong CLI control path. | #689–692. [378742](run/) retained failure images and passed the corresponding interaction and CLI checks. |
| [378738](jobs/378738.pbs.txt) | No process start on n097. | The scheduler held the job and [378741](jobs/378741.log.txt) executed the core checks on gpu015. |
| [378756](jobs/378756.log.txt) | Legacy window observer could no longer identify the active trace. | #693, [378757](viewer/) used the original key sequence. |
| [378759](jobs/378759.log.txt) | The verifier equated free sites with whole monomers. | #694, [378762](analysis/) checked the same ten saved exports against separate molecule and site balances. |
| [378765](jobs/378765.log.txt), [378767](jobs/378767.log.txt), [378768](jobs/378768.log.txt), [378769](jobs/378769.log.txt) | Quick shortcuts could be missed. A modal picker admitted a start request. The keyboard-only test omitted a texture response. | #695–697, [large data](explore/) and [378770 controls](dialog/). No starts behind the picker after correction. |
| [378775](jobs/378775.log.txt), [378778](jobs/378778.log.txt) | The display probe used an obsolete field and then a deprecated accessor. | #698, compiled under strict warnings and read a real frame in [378779](jobs/378779.log.txt). |
| [378789](jobs/378789.log.txt) | Invalid quoting in the offline guide checker. | #699, [378790](jobs/378790.log.txt) tested both package layouts. |
| [378791](jobs/378791.log.txt) | Close fixed centers plus one random orientation failed legitimately. | #700, [378794](placement/) and [378837](jobs/378837.log.txt) preserved the rejection in both releases and compared recorded random placement separately. |
| [378797](jobs/378797.log.txt), [378798](jobs/378798.log.txt) | The new timing observer failed formatting and then a Clippy check of pixel grouping. Neither collected trial data. | [378799](jobs/378799.log.txt) passed both checks. |
| [378811](jobs/378811.log.txt) | Warm-up SVG verifier also counted the legend as a data curve. | #703, [378813](preflight/) checked the actual saved curve and legend. |
| [378814](jobs/378814.log.txt), [378819](jobs/378819.log.txt) | All trials completed before a summary indexing error. Independent sorting first produced different delimiters. | #704, [378820](performance/) reprocessed all original observations and compared every median. #705 corrected an observed display overshoot in [378825 and 378828](reversals/) without changing exported values. |
| [378839](delivery/launch-378839.txt), [378842](delivery/launch-378842.txt) | Scheduler exit −3 on n050, zero launched scripts. | [378844](jobs/378844.log.txt) and [378845](jobs/378845.log.txt) ran on different available hosts. |

[Preflight](preflight/) records two additional findings #701 and #702
about pinning the reviewed sources and selecting the correct previous
wheel from a multi-platform directory. These were checked before the
joint run. #706 was a [hosted keyboard library issue](platforms/arm-display/).
The [Windows display result](platforms/windows-x86_64/native-display.log.txt)
records the unavailable OpenGL 2.0 context on the runner. Its Python
wheel and model check still ran successfully. The desktop has no Windows
package.

[Both Apple Silicon requests](platforms/) in 52628302765 went
unassigned, so the overall hosted check is marked failed. The [final
job metadata](platforms/attempt-2.json) retains the service diagnostics.
Neither attempt executed a platform test. No macOS ARM64 artifact
was produced or substituted.

The Kodiak keyboard library reported unrecognized `dead_hamza` entries
in the host's compose table. The X11 events, Unicode path, parameter
values, button clicks and emitted files met the recorded checks. No
system keyboard table was changed. International text input outside
the observed cases is unqualified.
