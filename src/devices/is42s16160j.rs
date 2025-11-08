/// ISSI IS42S16160J SDRAM
#[allow(unused)]

/// Speed Grade 7
pub mod is42s16160j_7 {
    use crate::sdram::{SdramChip, SdramConfiguration, SdramTiming};

    const BURST_LENGTH_1: u16 = 0x0000;
    const BURST_LENGTH_2: u16 = 0x0001;
    const BURST_LENGTH_4: u16 = 0x0002;
    const BURST_LENGTH_8: u16 = 0x0004;
    const BURST_TYPE_SEQUENTIAL: u16 = 0x0000;
    const BURST_TYPE_INTERLEAVED: u16 = 0x0008;
    const CAS_LATENCY_2: u16 = 0x0020;
    const CAS_LATENCY_3: u16 = 0x0030;
    const OPERATING_MODE_STANDARD: u16 = 0x0000;
    const WRITEBURST_MODE_PROGRAMMED: u16 = 0x0000;
    const WRITEBURST_MODE_SINGLE: u16 = 0x0200;

    /// Is42s16160j with Speed Grade 7
    ///
    /// Configured with CAS latency 3, limited 143MHz
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Is42s16160j {}

    impl SdramChip for Is42s16160j {
        const MODE_REGISTER: u16 = BURST_LENGTH_1
            | BURST_TYPE_SEQUENTIAL
            | CAS_LATENCY_3
            | OPERATING_MODE_STANDARD
            | WRITEBURST_MODE_SINGLE;

        const TIMING: SdramTiming = SdramTiming {
            startup_delay_ns: 100_000,    // 100 µs
            max_sd_clock_hz: 143_000_000, // 143 MHz
            refresh_period_ns: 7_813,     // 64ms / (8192 rows) = 7812.5ns
            mode_register_to_active: 2,   // tMRD = 2 cycles
            exit_self_refresh: 7,         // tXSR = 70ns
            active_to_precharge: 4,       // tRAS = 37ns
            row_cycle: 6,                 // tRC = 60ns
            row_precharge: 2,             // tRP = 15ns
            row_to_column: 2,             // tRCD = 15ns
        };

        const CONFIG: SdramConfiguration = SdramConfiguration {
            column_bits: 9,
            row_bits: 13,
            memory_data_width: 16, // 16-bit
            internal_banks: 4,     // 4 internal banks
            cas_latency: 3,        // CAS latency = 3
            write_protection: false,
            read_burst: true,
            read_pipe_delay_cycles: 0,
        };
    }
}
