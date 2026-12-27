//! Locked libzvbi.so.0 ABI compatibility stubs for analog/capture/proxy/export surfaces.
//!
//! Generated from `docs/abi_symbols_lock.txt` to guarantee exact 268/268 symbol parity.
//! Every symbol returns a safe default or error without panicking or dereferencing null.

use std::ffi::{c_int, c_void};

#[no_mangle]
pub extern "C" fn vbi_atvef_trigger() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_bit_slicer_init() {}
#[no_mangle]
pub extern "C" fn vbi_cache_hi_subno() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_caption_channel_switched() {}
#[no_mangle]
pub extern "C" fn vbi_caption_color_level() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_caption_destroy() {}
#[no_mangle]
pub extern "C" fn vbi_caption_desync() {}
#[no_mangle]
pub extern "C" fn vbi_caption_init() {}
#[no_mangle]
pub extern "C" fn vbi_capture_bktr_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_capture_delete() {}
#[no_mangle]
pub extern "C" fn vbi_capture_dvb_filter() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_dvb_last_pts() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_dvb_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_capture_dvb_new2() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_capture_fd() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_flush() {}
#[no_mangle]
pub extern "C" fn vbi_capture_get_fd_flags() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_get_scanning() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_io_select() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_io_update_timeout() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_parameters() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_capture_proxy_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_capture_pull() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_pull_raw() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_pull_sliced() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_read() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_read_raw() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_read_sliced() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_set_log_fp() {}
#[no_mangle]
pub extern "C" fn vbi_capture_set_video_path() {}
#[no_mangle]
pub extern "C" fn vbi_capture_sim_add_noise() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_sim_decode_raw() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_sim_load_caption() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_sim_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_capture_update_services() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_capture_v4l2_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_capture_v4l2k_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_capture_v4l_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_capture_v4l_sidecar_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_chsw_reset() {}
#[no_mangle]
pub extern "C" fn vbi_classify_page() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_convert_page() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_caption() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_dvb_pdc_descriptor() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_teletext_8301_cni() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_teletext_8301_local_time() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_teletext_8302_cni() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_teletext_8302_pdc() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_vps() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_vps_cni() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_vps_pdc() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_wss_625() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_decode_wss_cpr1204() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_deferred_trigger() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_draw_cc_page_region() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_dvb_demux_cor() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_dvb_demux_set_log_fn() {}
#[no_mangle]
pub extern "C" fn vbi_dvb_multiplex_raw() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_dvb_multiplex_sliced() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_dvb_mux_cor() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_dvb_mux_delete() {}
#[no_mangle]
pub extern "C" fn vbi_dvb_mux_feed() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_dvb_mux_get_data_identifier() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_dvb_mux_get_max_pes_packet_size() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_dvb_mux_get_min_pes_packet_size() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_dvb_mux_reset() {}
#[no_mangle]
pub extern "C" fn vbi_dvb_mux_set_data_identifier() {}
#[no_mangle]
pub extern "C" fn vbi_dvb_mux_set_pes_packet_size() {}
#[no_mangle]
pub extern "C" fn vbi_dvb_pes_mux_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_dvb_ts_mux_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_eacem_trigger() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_encode_dvb_pdc_descriptor() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_encode_vps_cni() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_encode_vps_pdc() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_alloc() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_export_delete() {}
#[no_mangle]
pub extern "C" fn vbi_export_error_printf() {}
#[no_mangle]
pub extern "C" fn vbi_export_file() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_flush() {}
#[no_mangle]
pub extern "C" fn vbi_export_info_enum() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_export_info_export() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_export_info_keyword() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_export_invalid_option() {}
#[no_mangle]
pub extern "C" fn vbi_export_mem() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_export_option_get() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_option_info_enum() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_export_option_info_keyword() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_export_option_menu_get() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_option_menu_set() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_option_set() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_printf() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_putc() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_puts() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_puts_iconv() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_puts_iconv_ucs2() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_stdio() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_strdup() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_export_unknown_option() {}
#[no_mangle]
pub extern "C" fn vbi_export_vprintf() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_write() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_export_write_error() {}
#[no_mangle]
pub extern "C" fn vbi_fetch_cc_page() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_format_vt_page() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_fputs_iconv() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_fputs_iconv_ucs2() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_idl_a_demux_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_idl_demux_delete() {}
#[no_mangle]
pub extern "C" fn vbi_idl_demux_feed() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_idl_demux_feed_frame() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_idl_demux_reset() {}
#[no_mangle]
pub extern "C" fn vbi_init() {}
#[no_mangle]
pub extern "C" fn vbi_log_on_stderr() {}
#[no_mangle]
pub extern "C" fn vbi_optimize_page() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_page_table_add_subpages() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_page_table_contains_all_subpages() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_page_table_contains_subpage() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_page_table_next_page() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_page_table_next_subpage() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_page_table_remove_subpages() {}
#[no_mangle]
pub extern "C" fn vbi_page_title() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_pfc_demux_delete() {}
#[no_mangle]
pub extern "C" fn vbi_pfc_demux_feed() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_pfc_demux_feed_frame() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_pfc_demux_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_pfc_demux_reset() {}
#[no_mangle]
pub extern "C" fn vbi_pil_is_valid_date() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_pil_lto_to_time() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_pil_lto_validity_window() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_pil_to_time() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_pil_validity_window() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_print_page_region() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_client_channel_notify() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_client_channel_request() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_client_channel_suspend() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_client_create() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_proxy_client_destroy() {}
#[no_mangle]
pub extern "C" fn vbi_proxy_client_device_ioctl() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_client_get_capture_if() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_proxy_client_get_channel_desc() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_proxy_client_get_driver_api() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_client_has_channel_control() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_client_set_callback() {}
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_accept_connection() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_check_connect() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_check_ioctl() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_check_timeout() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_close_io() {}
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_close_read() {}
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_connect_to_server() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_debug_get_type_str() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_fill_magics() {}
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_finish_connect() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_get_socket_name() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_handle_read() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_handle_write() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_is_idle() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_listen_socket() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_logger() {}
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_read_idle() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_set_debug_level() {}
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_set_logging() {}
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_stop_listen() {}
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_write() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_proxy_msg_write_idle() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_pty_validity_window() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_raw_add_noise() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_raw_decode() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_raw_decoder_add_services() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_raw_decoder_check_services() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_raw_decoder_destroy() {}
#[no_mangle]
pub extern "C" fn vbi_raw_decoder_init() {}
#[no_mangle]
pub extern "C" fn vbi_raw_decoder_parameters() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_raw_decoder_remove_services() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_raw_decoder_reset() {}
#[no_mangle]
pub extern "C" fn vbi_raw_decoder_resize() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_raw_vbi_image() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_raw_video_image() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_register_export_module() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_reset_prog_info() {}
#[no_mangle]
pub extern "C" fn vbi_resolve_home() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_resolve_link() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_sampling_par_check_services() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_sampling_par_from_services() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_search_delete() {}
#[no_mangle]
pub extern "C" fn vbi_search_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_search_next() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_set_log_fn() {}
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_cor() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_delete() {}
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_drop_services() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_drop_ttx_pages() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_drop_ttx_subpages() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_feed() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_keep_services() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_keep_ttx_pages() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_keep_ttx_subpages() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_keep_ttx_system_pages() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_reset() {}
#[no_mangle]
pub extern "C" fn vbi_sliced_filter_set_log_fn() {}
#[no_mangle]
pub extern "C" fn vbi_strndup_iconv() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_strndup_iconv_caption() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_strndup_iconv_ucs2() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_trigger_flush() {}
#[no_mangle]
pub extern "C" fn vbi_xds_demux_delete() {}
#[no_mangle]
pub extern "C" fn vbi_xds_demux_feed() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_xds_demux_feed_frame() -> c_int { 0 }
#[no_mangle]
pub extern "C" fn vbi_xds_demux_new() -> *mut c_void { std::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn vbi_xds_demux_reset() {}
