use defmt::debug;
use embassy_rp::adc::{Adc, Async, Channel};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use crate::display::tasks::PANEL_WIDTH;
use crate::orchestration::event::{Event, EVENT_CHANNEL};

pub(crate) const ADC_RESOLUTION: i32 = 4096;
pub(crate) static PROCESS_SAMPLES_HANDLER: Signal<CriticalSectionRawMutex, ProcessSamples> = Signal::new();
pub(crate) const MIC_SAMPLE_BLOCK_SIZE: usize = PANEL_WIDTH * 2;
pub(crate) const READS_PER_SAMPLE: usize = 96;

pub(crate) struct ProcessSamples(pub [f32; MIC_SAMPLE_BLOCK_SIZE]);

#[embassy_executor::task]
pub(crate) async fn samples_read_task(
    mut adc: Adc<'static, Async>,
    mut adc_channel: Channel<'static>,
) {
    debug!("samples_read_task");
    let sender = EVENT_CHANNEL.sender();
    let mut samples = [0.0; MIC_SAMPLE_BLOCK_SIZE];

    loop {
        for i in 0..MIC_SAMPLE_BLOCK_SIZE {
            let mut sum = 0.0f32;
            for _ in 0..READS_PER_SAMPLE {
                sum += adc.read(&mut adc_channel).await.unwrap() as f32;
            }
            samples[i] = sum / READS_PER_SAMPLE as f32;
        }
        sender.send(Event::SamplesRead(samples)).await;
        samples = [0.0; MIC_SAMPLE_BLOCK_SIZE];
    }
}


#[embassy_executor::task]
pub(crate) async fn samples_processing_task() {
    debug!("samples_processing_task");
    let sender = EVENT_CHANNEL.sender();

    loop {
        let mut samples = PROCESS_SAMPLES_HANDLER.wait().await;
        let spectrum = microfft::real::rfft_128(&mut samples.0);
        spectrum[0].re = 0.0;
        sender.send(Event::SamplesProcessed(*spectrum)).await;
    }
}