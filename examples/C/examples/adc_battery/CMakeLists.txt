if (TARGET tinyusb_device)
    add_executable(adc_battery
            adc_battery.c
            )

    # pull in common dependencies
    target_link_libraries(adc_battery pico_stdlib bsp)

    # enable usb output, disable uart output
    pico_enable_stdio_usb(adc_battery 1)
    pico_enable_stdio_uart(adc_battery 0)

    # create map/bin/hex/uf2 file etc.
    pico_add_extra_outputs(adc_battery)

    # add url via pico_set_program_url
    # example_auto_set_url(adc_battery)
elseif(PICO_ON_DEVICE)
    message("Skipping adc_battery because TinyUSB submodule is not initialized in the SDK")
endif()
