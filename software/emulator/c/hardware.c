#include "sim.h"

#include "configs/config.h"
#include "configs/config_pcf85263a.h"

#include "xmc_gpio.h"

#include "communication.h"
#include "pcf85263a.h"

void sim_init(void) {
	sim_gpio_drive(PCF85263A_INT_PIN, true); // No alarm

	communication_init();
	pcf85263a_init();
}

void sim_tick(void) {
	communication_tick();
	pcf85263a_tick();
}
