//! 规则元数据（regen 工具生成，勿手改）：规则号常量、规则文本、上游 C 动作。
//! 编号 = lemon 的 iRule：有动作规则在前、无动作规则在后（各保持出现序），
//! 已与 yyRuleName[] 1:1 校验。

#![allow(clippy::all)]

pub const R_explain_1: i32 = 0;
pub const R_explain_2: i32 = 1;
pub const R_cmdx_1: i32 = 2;
pub const R_cmd_1: i32 = 3;
pub const R_transtype_1: i32 = 4;
pub const R_transtype_2: i32 = 5;
pub const R_transtype_3: i32 = 6;
pub const R_transtype_4: i32 = 7;
pub const R_cmd_2: i32 = 8;
pub const R_cmd_3: i32 = 9;
pub const R_cmd_4: i32 = 10;
pub const R_cmd_5: i32 = 11;
pub const R_cmd_6: i32 = 12;
pub const R_create_table_1: i32 = 13;
pub const R_createkw_1: i32 = 14;
pub const R_ifnotexists_1: i32 = 15;
pub const R_ifnotexists_2: i32 = 16;
pub const R_temp_1: i32 = 17;
pub const R_temp_2: i32 = 18;
pub const R_create_table_args_1: i32 = 19;
pub const R_create_table_args_2: i32 = 20;
pub const R_table_option_set_1: i32 = 21;
pub const R_table_option_set_2: i32 = 22;
pub const R_table_option_1: i32 = 23;
pub const R_table_option_2: i32 = 24;
pub const R_columnname_1: i32 = 25;
pub const R_typetoken_1: i32 = 26;
pub const R_typetoken_2: i32 = 27;
pub const R_typetoken_3: i32 = 28;
pub const R_typename_1: i32 = 29;
pub const R_scanpt_1: i32 = 30;
pub const R_scantok_1: i32 = 31;
pub const R_ccons_1: i32 = 32;
pub const R_ccons_2: i32 = 33;
pub const R_ccons_3: i32 = 34;
pub const R_ccons_4: i32 = 35;
pub const R_ccons_5: i32 = 36;
pub const R_ccons_6: i32 = 37;
pub const R_ccons_7: i32 = 38;
pub const R_ccons_8: i32 = 39;
pub const R_ccons_9: i32 = 40;
pub const R_ccons_10: i32 = 41;
pub const R_ccons_11: i32 = 42;
pub const R_ccons_12: i32 = 43;
pub const R_ccons_13: i32 = 44;
pub const R_generated_1: i32 = 45;
pub const R_generated_2: i32 = 46;
pub const R_autoinc_1: i32 = 47;
pub const R_autoinc_2: i32 = 48;
pub const R_refargs_1: i32 = 49;
pub const R_refargs_2: i32 = 50;
pub const R_refarg_1: i32 = 51;
pub const R_refarg_2: i32 = 52;
pub const R_refarg_3: i32 = 53;
pub const R_refarg_4: i32 = 54;
pub const R_refact_1: i32 = 55;
pub const R_refact_2: i32 = 56;
pub const R_refact_3: i32 = 57;
pub const R_refact_4: i32 = 58;
pub const R_refact_5: i32 = 59;
pub const R_defer_subclause_1: i32 = 60;
pub const R_defer_subclause_2: i32 = 61;
pub const R_init_deferred_pred_opt_1: i32 = 62;
pub const R_init_deferred_pred_opt_2: i32 = 63;
pub const R_init_deferred_pred_opt_3: i32 = 64;
pub const R_conslist_opt_1: i32 = 65;
pub const R_tconscomma_1: i32 = 66;
pub const R_tcons_1: i32 = 67;
pub const R_tcons_2: i32 = 68;
pub const R_tcons_3: i32 = 69;
pub const R_tcons_4: i32 = 70;
pub const R_tcons_5: i32 = 71;
pub const R_defer_subclause_opt_1: i32 = 72;
pub const R_onconf_1: i32 = 73;
pub const R_onconf_2: i32 = 74;
pub const R_orconf_1: i32 = 75;
pub const R_orconf_2: i32 = 76;
pub const R_resolvetype_1: i32 = 77;
pub const R_resolvetype_2: i32 = 78;
pub const R_cmd_7: i32 = 79;
pub const R_ifexists_1: i32 = 80;
pub const R_ifexists_2: i32 = 81;
pub const R_cmd_8: i32 = 82;
pub const R_cmd_9: i32 = 83;
pub const R_cmd_10: i32 = 84;
pub const R_select_1: i32 = 85;
pub const R_select_2: i32 = 86;
pub const R_select_3: i32 = 87;
pub const R_selectnowith_1: i32 = 88;
pub const R_multiselect_op_1: i32 = 89;
pub const R_multiselect_op_2: i32 = 90;
pub const R_multiselect_op_3: i32 = 91;
pub const R_oneselect_1: i32 = 92;
pub const R_oneselect_2: i32 = 93;
pub const R_values_1: i32 = 94;
pub const R_oneselect_3: i32 = 95;
pub const R_mvalues_1: i32 = 96;
pub const R_mvalues_2: i32 = 97;
pub const R_distinct_1: i32 = 98;
pub const R_distinct_2: i32 = 99;
pub const R_distinct_3: i32 = 100;
pub const R_sclp_1: i32 = 101;
pub const R_selcollist_1: i32 = 102;
pub const R_selcollist_2: i32 = 103;
pub const R_selcollist_3: i32 = 104;
pub const R_as_1: i32 = 105;
pub const R_as_2: i32 = 106;
pub const R_from_1: i32 = 107;
pub const R_from_2: i32 = 108;
pub const R_stl_prefix_1: i32 = 109;
pub const R_stl_prefix_2: i32 = 110;
pub const R_seltablist_1: i32 = 111;
pub const R_seltablist_2: i32 = 112;
pub const R_seltablist_3: i32 = 113;
pub const R_seltablist_4: i32 = 114;
pub const R_seltablist_5: i32 = 115;
pub const R_dbnm_1: i32 = 116;
pub const R_dbnm_2: i32 = 117;
pub const R_fullname_1: i32 = 118;
pub const R_fullname_2: i32 = 119;
pub const R_xfullname_1: i32 = 120;
pub const R_xfullname_2: i32 = 121;
pub const R_xfullname_3: i32 = 122;
pub const R_xfullname_4: i32 = 123;
pub const R_joinop_1: i32 = 124;
pub const R_joinop_2: i32 = 125;
pub const R_joinop_3: i32 = 126;
pub const R_joinop_4: i32 = 127;
pub const R_on_using_1: i32 = 128;
pub const R_on_using_2: i32 = 129;
pub const R_on_using_3: i32 = 130;
pub const R_indexed_opt_1: i32 = 131;
pub const R_indexed_by_1: i32 = 132;
pub const R_indexed_by_2: i32 = 133;
pub const R_orderby_opt_1: i32 = 134;
pub const R_orderby_opt_2: i32 = 135;
pub const R_sortlist_1: i32 = 136;
pub const R_sortlist_2: i32 = 137;
pub const R_sortorder_1: i32 = 138;
pub const R_sortorder_2: i32 = 139;
pub const R_sortorder_3: i32 = 140;
pub const R_nulls_1: i32 = 141;
pub const R_nulls_2: i32 = 142;
pub const R_nulls_3: i32 = 143;
pub const R_groupby_opt_1: i32 = 144;
pub const R_groupby_opt_2: i32 = 145;
pub const R_having_opt_1: i32 = 146;
pub const R_having_opt_2: i32 = 147;
pub const R_limit_opt_1: i32 = 148;
pub const R_limit_opt_2: i32 = 149;
pub const R_limit_opt_3: i32 = 150;
pub const R_limit_opt_4: i32 = 151;
pub const R_cmd_11: i32 = 152;
pub const R_where_opt_1: i32 = 153;
pub const R_where_opt_2: i32 = 154;
pub const R_where_opt_ret_1: i32 = 155;
pub const R_where_opt_ret_2: i32 = 156;
pub const R_where_opt_ret_3: i32 = 157;
pub const R_where_opt_ret_4: i32 = 158;
pub const R_cmd_12: i32 = 159;
pub const R_setlist_1: i32 = 160;
pub const R_setlist_2: i32 = 161;
pub const R_setlist_3: i32 = 162;
pub const R_setlist_4: i32 = 163;
pub const R_cmd_13: i32 = 164;
pub const R_cmd_14: i32 = 165;
pub const R_upsert_1: i32 = 166;
pub const R_upsert_2: i32 = 167;
pub const R_upsert_3: i32 = 168;
pub const R_upsert_4: i32 = 169;
pub const R_upsert_5: i32 = 170;
pub const R_upsert_6: i32 = 171;
pub const R_returning_1: i32 = 172;
pub const R_insert_cmd_1: i32 = 173;
pub const R_insert_cmd_2: i32 = 174;
pub const R_idlist_opt_1: i32 = 175;
pub const R_idlist_opt_2: i32 = 176;
pub const R_idlist_1: i32 = 177;
pub const R_idlist_2: i32 = 178;
pub const R_expr_1: i32 = 179;
pub const R_expr_2: i32 = 180;
pub const R_expr_3: i32 = 181;
pub const R_expr_4: i32 = 182;
pub const R_term_1: i32 = 183;
pub const R_term_2: i32 = 184;
pub const R_term_3: i32 = 185;
pub const R_expr_5: i32 = 186;
pub const R_expr_6: i32 = 187;
pub const R_expr_7: i32 = 188;
pub const R_expr_8: i32 = 189;
pub const R_expr_9: i32 = 190;
pub const R_expr_10: i32 = 191;
pub const R_expr_11: i32 = 192;
pub const R_expr_12: i32 = 193;
pub const R_expr_13: i32 = 194;
pub const R_term_4: i32 = 195;
pub const R_expr_14: i32 = 196;
pub const R_expr_15: i32 = 197;
pub const R_expr_16: i32 = 198;
pub const R_expr_17: i32 = 199;
pub const R_expr_18: i32 = 200;
pub const R_expr_19: i32 = 201;
pub const R_expr_20: i32 = 202;
pub const R_expr_21: i32 = 203;
pub const R_expr_22: i32 = 204;
pub const R_likeop_1: i32 = 205;
pub const R_expr_23: i32 = 206;
pub const R_expr_24: i32 = 207;
pub const R_expr_25: i32 = 208;
pub const R_expr_26: i32 = 209;
pub const R_expr_27: i32 = 210;
pub const R_expr_28: i32 = 211;
pub const R_expr_29: i32 = 212;
pub const R_expr_30: i32 = 213;
pub const R_expr_31: i32 = 214;
pub const R_expr_32: i32 = 215;
pub const R_expr_33: i32 = 216;
pub const R_expr_34: i32 = 217;
pub const R_between_op_1: i32 = 218;
pub const R_between_op_2: i32 = 219;
pub const R_expr_35: i32 = 220;
pub const R_in_op_1: i32 = 221;
pub const R_in_op_2: i32 = 222;
pub const R_expr_36: i32 = 223;
pub const R_expr_37: i32 = 224;
pub const R_expr_38: i32 = 225;
pub const R_expr_39: i32 = 226;
pub const R_expr_40: i32 = 227;
pub const R_expr_41: i32 = 228;
pub const R_case_exprlist_1: i32 = 229;
pub const R_case_exprlist_2: i32 = 230;
pub const R_case_else_1: i32 = 231;
pub const R_case_else_2: i32 = 232;
pub const R_case_operand_1: i32 = 233;
pub const R_exprlist_1: i32 = 234;
pub const R_nexprlist_1: i32 = 235;
pub const R_nexprlist_2: i32 = 236;
pub const R_paren_exprlist_1: i32 = 237;
pub const R_paren_exprlist_2: i32 = 238;
pub const R_cmd_15: i32 = 239;
pub const R_uniqueflag_1: i32 = 240;
pub const R_uniqueflag_2: i32 = 241;
pub const R_eidlist_opt_1: i32 = 242;
pub const R_eidlist_opt_2: i32 = 243;
pub const R_eidlist_1: i32 = 244;
pub const R_eidlist_2: i32 = 245;
pub const R_collate_1: i32 = 246;
pub const R_collate_2: i32 = 247;
pub const R_cmd_16: i32 = 248;
pub const R_cmd_17: i32 = 249;
pub const R_cmd_18: i32 = 250;
pub const R_vinto_1: i32 = 251;
pub const R_vinto_2: i32 = 252;
pub const R_cmd_19: i32 = 253;
pub const R_cmd_20: i32 = 254;
pub const R_cmd_21: i32 = 255;
pub const R_cmd_22: i32 = 256;
pub const R_cmd_23: i32 = 257;
pub const R_plus_num_1: i32 = 258;
pub const R_minus_num_1: i32 = 259;
pub const R_cmd_24: i32 = 260;
pub const R_trigger_decl_1: i32 = 261;
pub const R_trigger_time_1: i32 = 262;
pub const R_trigger_time_2: i32 = 263;
pub const R_trigger_time_3: i32 = 264;
pub const R_trigger_event_1: i32 = 265;
pub const R_trigger_event_2: i32 = 266;
pub const R_trigger_event_3: i32 = 267;
pub const R_when_clause_1: i32 = 268;
pub const R_when_clause_2: i32 = 269;
pub const R_trigger_cmd_list_1: i32 = 270;
pub const R_trigger_cmd_list_2: i32 = 271;
pub const R_trnm_1: i32 = 272;
pub const R_tridxby_1: i32 = 273;
pub const R_tridxby_2: i32 = 274;
pub const R_trigger_cmd_1: i32 = 275;
pub const R_trigger_cmd_2: i32 = 276;
pub const R_trigger_cmd_3: i32 = 277;
pub const R_trigger_cmd_4: i32 = 278;
pub const R_expr_42: i32 = 279;
pub const R_expr_43: i32 = 280;
pub const R_raisetype_1: i32 = 281;
pub const R_raisetype_2: i32 = 282;
pub const R_raisetype_3: i32 = 283;
pub const R_cmd_25: i32 = 284;
pub const R_cmd_26: i32 = 285;
pub const R_cmd_27: i32 = 286;
pub const R_key_opt_1: i32 = 287;
pub const R_key_opt_2: i32 = 288;
pub const R_cmd_28: i32 = 289;
pub const R_cmd_29: i32 = 290;
pub const R_cmd_30: i32 = 291;
pub const R_cmd_31: i32 = 292;
pub const R_cmd_32: i32 = 293;
pub const R_cmd_33: i32 = 294;
pub const R_cmd_34: i32 = 295;
pub const R_add_column_fullname_1: i32 = 296;
pub const R_cmd_35: i32 = 297;
pub const R_cmd_36: i32 = 298;
pub const R_cmd_37: i32 = 299;
pub const R_create_vtab_1: i32 = 300;
pub const R_vtabarg_1: i32 = 301;
pub const R_vtabargtoken_1: i32 = 302;
pub const R_vtabargtoken_2: i32 = 303;
pub const R_lp_1: i32 = 304;
pub const R_with_1: i32 = 305;
pub const R_with_2: i32 = 306;
pub const R_wqas_1: i32 = 307;
pub const R_wqas_2: i32 = 308;
pub const R_wqas_3: i32 = 309;
pub const R_wqitem_1: i32 = 310;
pub const R_withnm_1: i32 = 311;
pub const R_wqlist_1: i32 = 312;
pub const R_wqlist_2: i32 = 313;
pub const R_windowdefn_list_1: i32 = 314;
pub const R_windowdefn_1: i32 = 315;
pub const R_window_1: i32 = 316;
pub const R_window_2: i32 = 317;
pub const R_window_3: i32 = 318;
pub const R_window_4: i32 = 319;
pub const R_window_5: i32 = 320;
pub const R_frame_opt_1: i32 = 321;
pub const R_frame_opt_2: i32 = 322;
pub const R_frame_opt_3: i32 = 323;
pub const R_range_or_rows_1: i32 = 324;
pub const R_frame_bound_s_1: i32 = 325;
pub const R_frame_bound_s_2: i32 = 326;
pub const R_frame_bound_e_1: i32 = 327;
pub const R_frame_bound_e_2: i32 = 328;
pub const R_frame_bound_1: i32 = 329;
pub const R_frame_bound_2: i32 = 330;
pub const R_frame_exclude_opt_1: i32 = 331;
pub const R_frame_exclude_opt_2: i32 = 332;
pub const R_frame_exclude_1: i32 = 333;
pub const R_frame_exclude_2: i32 = 334;
pub const R_frame_exclude_3: i32 = 335;
pub const R_window_clause_1: i32 = 336;
pub const R_filter_over_1: i32 = 337;
pub const R_filter_over_2: i32 = 338;
pub const R_filter_over_3: i32 = 339;
pub const R_over_clause_1: i32 = 340;
pub const R_over_clause_2: i32 = 341;
pub const R_filter_clause_1: i32 = 342;
pub const R_term_5: i32 = 343;
pub const R_input_1: i32 = 344;
pub const R_cmdlist_1: i32 = 345;
pub const R_cmdlist_2: i32 = 346;
pub const R_ecmd_1: i32 = 347;
pub const R_ecmd_2: i32 = 348;
pub const R_ecmd_3: i32 = 349;
pub const R_trans_opt_1: i32 = 350;
pub const R_trans_opt_2: i32 = 351;
pub const R_trans_opt_3: i32 = 352;
pub const R_savepoint_opt_1: i32 = 353;
pub const R_savepoint_opt_2: i32 = 354;
pub const R_cmd_38: i32 = 355;
pub const R_table_option_set_3: i32 = 356;
pub const R_columnlist_1: i32 = 357;
pub const R_columnlist_2: i32 = 358;
pub const R_nm_1: i32 = 359;
pub const R_nm_2: i32 = 360;
pub const R_typetoken_4: i32 = 361;
pub const R_typename_2: i32 = 362;
pub const R_signed_1: i32 = 363;
pub const R_signed_2: i32 = 364;
pub const R_carglist_1: i32 = 365;
pub const R_carglist_2: i32 = 366;
pub const R_ccons_14: i32 = 367;
pub const R_ccons_15: i32 = 368;
pub const R_ccons_16: i32 = 369;
pub const R_conslist_opt_2: i32 = 370;
pub const R_conslist_1: i32 = 371;
pub const R_conslist_2: i32 = 372;
pub const R_tconscomma_2: i32 = 373;
pub const R_defer_subclause_opt_2: i32 = 374;
pub const R_resolvetype_3: i32 = 375;
pub const R_selectnowith_2: i32 = 376;
pub const R_oneselect_4: i32 = 377;
pub const R_sclp_2: i32 = 378;
pub const R_as_3: i32 = 379;
pub const R_indexed_opt_2: i32 = 380;
pub const R_returning_2: i32 = 381;
pub const R_expr_44: i32 = 382;
pub const R_likeop_2: i32 = 383;
pub const R_case_operand_2: i32 = 384;
pub const R_exprlist_2: i32 = 385;
pub const R_nmnum_1: i32 = 386;
pub const R_nmnum_2: i32 = 387;
pub const R_nmnum_3: i32 = 388;
pub const R_nmnum_4: i32 = 389;
pub const R_nmnum_5: i32 = 390;
pub const R_plus_num_2: i32 = 391;
pub const R_foreach_clause_1: i32 = 392;
pub const R_foreach_clause_2: i32 = 393;
pub const R_trnm_2: i32 = 394;
pub const R_tridxby_3: i32 = 395;
pub const R_database_kw_opt_1: i32 = 396;
pub const R_database_kw_opt_2: i32 = 397;
pub const R_kwcolumn_opt_1: i32 = 398;
pub const R_kwcolumn_opt_2: i32 = 399;
pub const R_vtabarglist_1: i32 = 400;
pub const R_vtabarglist_2: i32 = 401;
pub const R_vtabarg_2: i32 = 402;
pub const R_anylist_1: i32 = 403;
pub const R_anylist_2: i32 = 404;
pub const R_anylist_3: i32 = 405;
pub const R_with_3: i32 = 406;
pub const R_windowdefn_list_2: i32 = 407;
pub const R_window_6: i32 = 408;

pub static RULE_TEXT: &[&str] = &[
    "explain ::= EXPLAIN","explain ::= EXPLAIN QUERY PLAN","cmdx ::= cmd","cmd ::= BEGIN transtype trans_opt","transtype ::=","transtype ::= DEFERRED","transtype ::= IMMEDIATE","transtype ::= EXCLUSIVE",
    "cmd ::= COMMIT|END trans_opt","cmd ::= ROLLBACK trans_opt","cmd ::= SAVEPOINT nm","cmd ::= RELEASE savepoint_opt nm","cmd ::= ROLLBACK trans_opt TO savepoint_opt nm","create_table ::= createkw temp TABLE ifnotexists nm dbnm","createkw ::= CREATE","ifnotexists ::=",
    "ifnotexists ::= IF NOT EXISTS","temp ::= TEMP","temp ::=","create_table_args ::= LP columnlist conslist_opt RP table_option_set","create_table_args ::= AS select","table_option_set ::=","table_option_set ::= table_option_set COMMA table_option","table_option ::= WITHOUT nm",
    "table_option ::= nm","columnname ::= nm typetoken","typetoken ::=","typetoken ::= typename LP signed RP","typetoken ::= typename LP signed COMMA signed RP","typename ::= typename ID|STRING","scanpt ::=","scantok ::=",
    "ccons ::= CONSTRAINT nm","ccons ::= DEFAULT scantok term","ccons ::= DEFAULT LP expr RP","ccons ::= DEFAULT PLUS scantok term","ccons ::= DEFAULT MINUS scantok term","ccons ::= DEFAULT scantok ID|INDEXED","ccons ::= NOT NULL onconf","ccons ::= PRIMARY KEY sortorder onconf autoinc",
    "ccons ::= UNIQUE onconf","ccons ::= CHECK LP expr RP","ccons ::= REFERENCES nm eidlist_opt refargs","ccons ::= defer_subclause","ccons ::= COLLATE ID|STRING","generated ::= LP expr RP","generated ::= LP expr RP ID","autoinc ::=",
    "autoinc ::= AUTOINCR","refargs ::=","refargs ::= refargs refarg","refarg ::= MATCH nm","refarg ::= ON INSERT refact","refarg ::= ON DELETE refact","refarg ::= ON UPDATE refact","refact ::= SET NULL",
    "refact ::= SET DEFAULT","refact ::= CASCADE","refact ::= RESTRICT","refact ::= NO ACTION","defer_subclause ::= NOT DEFERRABLE init_deferred_pred_opt","defer_subclause ::= DEFERRABLE init_deferred_pred_opt","init_deferred_pred_opt ::=","init_deferred_pred_opt ::= INITIALLY DEFERRED",
    "init_deferred_pred_opt ::= INITIALLY IMMEDIATE","conslist_opt ::=","tconscomma ::= COMMA","tcons ::= CONSTRAINT nm","tcons ::= PRIMARY KEY LP sortlist autoinc RP onconf","tcons ::= UNIQUE LP sortlist RP onconf","tcons ::= CHECK LP expr RP onconf","tcons ::= FOREIGN KEY LP eidlist RP REFERENCES nm eidlist_opt refargs defer_subclause_opt",
    "defer_subclause_opt ::=","onconf ::=","onconf ::= ON CONFLICT resolvetype","orconf ::=","orconf ::= OR resolvetype","resolvetype ::= IGNORE","resolvetype ::= REPLACE","cmd ::= DROP TABLE ifexists fullname",
    "ifexists ::= IF EXISTS","ifexists ::=","cmd ::= createkw temp VIEW ifnotexists nm dbnm eidlist_opt AS select","cmd ::= DROP VIEW ifexists fullname","cmd ::= select","select ::= WITH wqlist selectnowith","select ::= WITH RECURSIVE wqlist selectnowith","select ::= selectnowith",
    "selectnowith ::= selectnowith multiselect_op oneselect","multiselect_op ::= UNION","multiselect_op ::= UNION ALL","multiselect_op ::= EXCEPT|INTERSECT","oneselect ::= SELECT distinct selcollist from where_opt groupby_opt having_opt orderby_opt limit_opt","oneselect ::= SELECT distinct selcollist from where_opt groupby_opt having_opt window_clause orderby_opt limit_opt","values ::= VALUES LP nexprlist RP","oneselect ::= mvalues",
    "mvalues ::= values COMMA LP nexprlist RP","mvalues ::= mvalues COMMA LP nexprlist RP","distinct ::= DISTINCT","distinct ::= ALL","distinct ::=","sclp ::=","selcollist ::= sclp scanpt expr scanpt as","selcollist ::= sclp scanpt STAR",
    "selcollist ::= sclp scanpt nm DOT STAR","as ::= AS nm","as ::=","from ::=","from ::= FROM seltablist","stl_prefix ::= seltablist joinop","stl_prefix ::=","seltablist ::= stl_prefix nm dbnm as on_using",
    "seltablist ::= stl_prefix nm dbnm as indexed_by on_using","seltablist ::= stl_prefix nm dbnm LP exprlist RP as on_using","seltablist ::= stl_prefix LP select RP as on_using","seltablist ::= stl_prefix LP seltablist RP as on_using","dbnm ::=","dbnm ::= DOT nm","fullname ::= nm","fullname ::= nm DOT nm",
    "xfullname ::= nm","xfullname ::= nm DOT nm","xfullname ::= nm DOT nm AS nm","xfullname ::= nm AS nm","joinop ::= COMMA|JOIN","joinop ::= JOIN_KW JOIN","joinop ::= JOIN_KW nm JOIN","joinop ::= JOIN_KW nm nm JOIN",
    "on_using ::= ON expr","on_using ::= USING LP idlist RP","on_using ::=","indexed_opt ::=","indexed_by ::= INDEXED BY nm","indexed_by ::= NOT INDEXED","orderby_opt ::=","orderby_opt ::= ORDER BY sortlist",
    "sortlist ::= sortlist COMMA expr sortorder nulls","sortlist ::= expr sortorder nulls","sortorder ::= ASC","sortorder ::= DESC","sortorder ::=","nulls ::= NULLS FIRST","nulls ::= NULLS LAST","nulls ::=",
    "groupby_opt ::=","groupby_opt ::= GROUP BY nexprlist","having_opt ::=","having_opt ::= HAVING expr","limit_opt ::=","limit_opt ::= LIMIT expr","limit_opt ::= LIMIT expr OFFSET expr","limit_opt ::= LIMIT expr COMMA expr",
    "cmd ::= with DELETE FROM xfullname indexed_opt where_opt_ret","where_opt ::=","where_opt ::= WHERE expr","where_opt_ret ::=","where_opt_ret ::= WHERE expr","where_opt_ret ::= RETURNING selcollist","where_opt_ret ::= WHERE expr RETURNING selcollist","cmd ::= with UPDATE orconf xfullname indexed_opt SET setlist from where_opt_ret",
    "setlist ::= setlist COMMA nm EQ expr","setlist ::= setlist COMMA LP idlist RP EQ expr","setlist ::= nm EQ expr","setlist ::= LP idlist RP EQ expr","cmd ::= with insert_cmd INTO xfullname idlist_opt select upsert","cmd ::= with insert_cmd INTO xfullname idlist_opt DEFAULT VALUES returning","upsert ::=","upsert ::= RETURNING selcollist",
    "upsert ::= ON CONFLICT LP sortlist RP where_opt DO UPDATE SET setlist where_opt upsert","upsert ::= ON CONFLICT LP sortlist RP where_opt DO NOTHING upsert","upsert ::= ON CONFLICT DO NOTHING returning","upsert ::= ON CONFLICT DO UPDATE SET setlist where_opt returning","returning ::= RETURNING selcollist","insert_cmd ::= INSERT orconf","insert_cmd ::= REPLACE","idlist_opt ::=",
    "idlist_opt ::= LP idlist RP","idlist ::= idlist COMMA nm","idlist ::= nm","expr ::= LP expr RP","expr ::= ID|INDEXED|JOIN_KW","expr ::= nm DOT nm","expr ::= nm DOT nm DOT nm","term ::= NULL|FLOAT|BLOB",
    "term ::= STRING","term ::= INTEGER","expr ::= VARIABLE","expr ::= expr COLLATE ID|STRING","expr ::= CAST LP expr AS typetoken RP","expr ::= ID|INDEXED|JOIN_KW LP distinct exprlist RP","expr ::= ID|INDEXED|JOIN_KW LP distinct exprlist ORDER BY sortlist RP","expr ::= ID|INDEXED|JOIN_KW LP STAR RP",
    "expr ::= ID|INDEXED|JOIN_KW LP distinct exprlist RP filter_over","expr ::= ID|INDEXED|JOIN_KW LP distinct exprlist ORDER BY sortlist RP filter_over","expr ::= ID|INDEXED|JOIN_KW LP STAR RP filter_over","term ::= CTIME_KW","expr ::= LP nexprlist COMMA expr RP","expr ::= expr AND expr","expr ::= expr OR expr","expr ::= expr LT|GT|GE|LE expr",
    "expr ::= expr EQ|NE expr","expr ::= expr BITAND|BITOR|LSHIFT|RSHIFT expr","expr ::= expr PLUS|MINUS expr","expr ::= expr STAR|SLASH|REM expr","expr ::= expr CONCAT expr","likeop ::= NOT LIKE_KW|MATCH","expr ::= expr likeop expr","expr ::= expr likeop expr ESCAPE expr",
    "expr ::= expr ISNULL|NOTNULL","expr ::= expr NOT NULL","expr ::= expr IS expr","expr ::= expr IS NOT expr","expr ::= expr IS NOT DISTINCT FROM expr","expr ::= expr IS DISTINCT FROM expr","expr ::= NOT expr","expr ::= BITNOT expr",
    "expr ::= PLUS|MINUS expr","expr ::= expr PTR expr","between_op ::= BETWEEN","between_op ::= NOT BETWEEN","expr ::= expr between_op expr AND expr","in_op ::= IN","in_op ::= NOT IN","expr ::= expr in_op LP exprlist RP",
    "expr ::= LP select RP","expr ::= expr in_op LP select RP","expr ::= expr in_op nm dbnm paren_exprlist","expr ::= EXISTS LP select RP","expr ::= CASE case_operand case_exprlist case_else END","case_exprlist ::= case_exprlist WHEN expr THEN expr","case_exprlist ::= WHEN expr THEN expr","case_else ::= ELSE expr",
    "case_else ::=","case_operand ::=","exprlist ::=","nexprlist ::= nexprlist COMMA expr","nexprlist ::= expr","paren_exprlist ::=","paren_exprlist ::= LP exprlist RP","cmd ::= createkw uniqueflag INDEX ifnotexists nm dbnm ON nm LP sortlist RP where_opt",
    "uniqueflag ::= UNIQUE","uniqueflag ::=","eidlist_opt ::=","eidlist_opt ::= LP eidlist RP","eidlist ::= eidlist COMMA nm collate sortorder","eidlist ::= nm collate sortorder","collate ::=","collate ::= COLLATE ID|STRING",
    "cmd ::= DROP INDEX ifexists fullname","cmd ::= VACUUM vinto","cmd ::= VACUUM nm vinto","vinto ::= INTO expr","vinto ::=","cmd ::= PRAGMA nm dbnm","cmd ::= PRAGMA nm dbnm EQ nmnum","cmd ::= PRAGMA nm dbnm LP nmnum RP",
    "cmd ::= PRAGMA nm dbnm EQ minus_num","cmd ::= PRAGMA nm dbnm LP minus_num RP","plus_num ::= PLUS INTEGER|FLOAT","minus_num ::= MINUS INTEGER|FLOAT","cmd ::= createkw trigger_decl BEGIN trigger_cmd_list END","trigger_decl ::= temp TRIGGER ifnotexists nm dbnm trigger_time trigger_event ON fullname foreach_clause when_clause","trigger_time ::= BEFORE|AFTER","trigger_time ::= INSTEAD OF",
    "trigger_time ::=","trigger_event ::= DELETE|INSERT","trigger_event ::= UPDATE","trigger_event ::= UPDATE OF idlist","when_clause ::=","when_clause ::= WHEN expr","trigger_cmd_list ::= trigger_cmd_list trigger_cmd SEMI","trigger_cmd_list ::= trigger_cmd SEMI",
    "trnm ::= nm DOT nm","tridxby ::= INDEXED BY nm","tridxby ::= NOT INDEXED","trigger_cmd ::= UPDATE orconf trnm tridxby SET setlist from where_opt scanpt","trigger_cmd ::= scanpt insert_cmd INTO trnm idlist_opt select upsert scanpt","trigger_cmd ::= DELETE FROM trnm tridxby where_opt scanpt","trigger_cmd ::= scanpt select scanpt","expr ::= RAISE LP IGNORE RP",
    "expr ::= RAISE LP raisetype COMMA expr RP","raisetype ::= ROLLBACK","raisetype ::= ABORT","raisetype ::= FAIL","cmd ::= DROP TRIGGER ifexists fullname","cmd ::= ATTACH database_kw_opt expr AS expr key_opt","cmd ::= DETACH database_kw_opt expr","key_opt ::=",
    "key_opt ::= KEY expr","cmd ::= REINDEX","cmd ::= REINDEX nm dbnm","cmd ::= ANALYZE","cmd ::= ANALYZE nm dbnm","cmd ::= ALTER TABLE fullname RENAME TO nm","cmd ::= ALTER TABLE add_column_fullname ADD kwcolumn_opt columnname carglist","cmd ::= ALTER TABLE fullname DROP kwcolumn_opt nm",
    "add_column_fullname ::= fullname","cmd ::= ALTER TABLE fullname RENAME kwcolumn_opt nm TO nm","cmd ::= create_vtab","cmd ::= create_vtab LP vtabarglist RP","create_vtab ::= createkw VIRTUAL TABLE ifnotexists nm dbnm USING nm","vtabarg ::=","vtabargtoken ::= ANY","vtabargtoken ::= lp anylist RP",
    "lp ::= LP","with ::= WITH wqlist","with ::= WITH RECURSIVE wqlist","wqas ::= AS","wqas ::= AS MATERIALIZED","wqas ::= AS NOT MATERIALIZED","wqitem ::= withnm eidlist_opt wqas LP select RP","withnm ::= nm",
    "wqlist ::= wqitem","wqlist ::= wqlist COMMA wqitem","windowdefn_list ::= windowdefn_list COMMA windowdefn","windowdefn ::= nm AS LP window RP","window ::= PARTITION BY nexprlist orderby_opt frame_opt","window ::= nm PARTITION BY nexprlist orderby_opt frame_opt","window ::= ORDER BY sortlist frame_opt","window ::= nm ORDER BY sortlist frame_opt",
    "window ::= nm frame_opt","frame_opt ::=","frame_opt ::= range_or_rows frame_bound_s frame_exclude_opt","frame_opt ::= range_or_rows BETWEEN frame_bound_s AND frame_bound_e frame_exclude_opt","range_or_rows ::= RANGE|ROWS|GROUPS","frame_bound_s ::= frame_bound","frame_bound_s ::= UNBOUNDED PRECEDING","frame_bound_e ::= frame_bound",
    "frame_bound_e ::= UNBOUNDED FOLLOWING","frame_bound ::= expr PRECEDING|FOLLOWING","frame_bound ::= CURRENT ROW","frame_exclude_opt ::=","frame_exclude_opt ::= EXCLUDE frame_exclude","frame_exclude ::= NO OTHERS","frame_exclude ::= CURRENT ROW","frame_exclude ::= GROUP|TIES",
    "window_clause ::= WINDOW windowdefn_list","filter_over ::= filter_clause over_clause","filter_over ::= over_clause","filter_over ::= filter_clause","over_clause ::= OVER LP window RP","over_clause ::= OVER nm","filter_clause ::= FILTER LP WHERE expr RP","term ::= QNUMBER",
    "input ::= cmdlist","cmdlist ::= cmdlist ecmd","cmdlist ::= ecmd","ecmd ::= SEMI","ecmd ::= cmdx SEMI","ecmd ::= explain cmdx SEMI","trans_opt ::=","trans_opt ::= TRANSACTION",
    "trans_opt ::= TRANSACTION nm","savepoint_opt ::= SAVEPOINT","savepoint_opt ::=","cmd ::= create_table create_table_args","table_option_set ::= table_option","columnlist ::= columnlist COMMA columnname carglist","columnlist ::= columnname carglist","nm ::= ID|INDEXED|JOIN_KW",
    "nm ::= STRING","typetoken ::= typename","typename ::= ID|STRING","signed ::= plus_num","signed ::= minus_num","carglist ::= carglist ccons","carglist ::=","ccons ::= NULL onconf",
    "ccons ::= GENERATED ALWAYS AS generated","ccons ::= AS generated","conslist_opt ::= COMMA conslist","conslist ::= conslist tconscomma tcons","conslist ::= tcons","tconscomma ::=","defer_subclause_opt ::= defer_subclause","resolvetype ::= raisetype",
    "selectnowith ::= oneselect","oneselect ::= values","sclp ::= selcollist COMMA","as ::= ID|STRING","indexed_opt ::= indexed_by","returning ::=","expr ::= term","likeop ::= LIKE_KW|MATCH",
    "case_operand ::= expr","exprlist ::= nexprlist","nmnum ::= plus_num","nmnum ::= nm","nmnum ::= ON","nmnum ::= DELETE","nmnum ::= DEFAULT","plus_num ::= INTEGER|FLOAT",
    "foreach_clause ::=","foreach_clause ::= FOR EACH ROW","trnm ::= nm","tridxby ::=","database_kw_opt ::= DATABASE","database_kw_opt ::=","kwcolumn_opt ::=","kwcolumn_opt ::= COLUMNKW",
    "vtabarglist ::= vtabarg","vtabarglist ::= vtabarglist COMMA vtabarg","vtabarg ::= vtabarg vtabargtoken","anylist ::=","anylist ::= anylist LP anylist RP","anylist ::= anylist ANY","with ::=","windowdefn_list ::= windowdefn",
    "window ::= frame_opt",
];

pub static RULE_C_ACTION: &[&str] = &[
    "if( pParse->pReprepare==0 ) pParse->explain = 1;","if( pParse->pReprepare==0 ) pParse->explain = 2;","sqlite3FinishCoding(pParse);","sqlite3BeginTransaction(pParse, Y);","A = TK_DEFERRED;","A = @X; /*A-overwrites-X*/","A = @X; /*A-overwrites-X*/","A = @X; /*A-overwrites-X*/",
    "sqlite3EndTransaction(pParse,@X);","sqlite3EndTransaction(pParse,@X);","sqlite3Savepoint(pParse, SAVEPOINT_BEGIN, &X);","sqlite3Savepoint(pParse, SAVEPOINT_RELEASE, &X);","sqlite3Savepoint(pParse, SAVEPOINT_ROLLBACK, &X);","sqlite3StartTable(pParse,&Y,&Z,T,0,0,E);","disableLookaside(pParse);","A = 0;",
    "A = 1;","A = pParse->db->init.busy==0;","A = 0;","sqlite3EndTable(pParse,&X,&E,F,0);","sqlite3EndTable(pParse,0,0,0,S);\n  sqlite3SelectDelete(pParse->db, S);","A = 0;","A = X|Y;","if( X.n==5 && sqlite3_strnicmp(X.z,\"rowid\",5)==0 ){\n    A = TF_WithoutRowid | TF_NoVisibleRowid;\n  }else{\n    A = 0;\n    sqlite3ErrorMsg(pParse, \"unknown table option: %.*s\", X.n, X.z);\n  }",
    "if( X.n==6 && sqlite3_strnicmp(X.z,\"strict\",6)==0 ){\n    A = TF_Strict;\n  }else{\n    A = 0;\n    sqlite3ErrorMsg(pParse, \"unknown table option: %.*s\", X.n, X.z);\n  }","sqlite3AddColumn(pParse,A,Y);","A.n = 0; A.z = 0;","A.n = (int)(&Y.z[Y.n] - A.z);","A.n = (int)(&Y.z[Y.n] - A.z);","A.n=Y.n+(int)(Y.z-A.z);","assert( yyLookahead!=YYNOCODE );\n  A = yyLookaheadToken.z;","assert( yyLookahead!=YYNOCODE );\n  A = yyLookaheadToken;",
    "ASSERT_IS_CREATE; pParse->u1.cr.constraintName = X;","sqlite3AddDefaultValue(pParse,X,A.z,&A.z[A.n]);","sqlite3AddDefaultValue(pParse,X,A.z+1,Z.z);","sqlite3AddDefaultValue(pParse,X,A.z,&Z.z[Z.n]);","Expr *p = sqlite3PExpr(pParse, TK_UMINUS, X, 0);\n  sqlite3AddDefaultValue(pParse,p,A.z,&Z.z[Z.n]);","Expr *p = tokenExpr(pParse, TK_STRING, X);\n  if( p ){\n    sqlite3ExprIdToTrueFalse(p);\n    testcase( p->op==TK_TRUEFALSE && sqlite3ExprTruthValue(p) );\n  }\n    sqlite3AddDefaultValue(pParse,p,X.z,X.z+X.n);","sqlite3AddNotNull(pParse, R);","sqlite3AddPrimaryKey(pParse,0,R,I,Z);",
    "sqlite3CreateIndex(pParse,0,0,0,0,R,0,0,0,0,\n                                   SQLITE_IDXTYPE_UNIQUE);","sqlite3AddCheckConstraint(pParse,X,A.z,B.z);","sqlite3CreateForeignKey(pParse,0,&T,TA,R);","sqlite3DeferForeignKey(pParse,D);","sqlite3AddCollateType(pParse, &C);","sqlite3AddGenerated(pParse,E,0);","sqlite3AddGenerated(pParse,E,&TYPE);","X = 0;",
    "X = 1;","A = OE_None*0x0101; /* EV: R-19803-45884 */","A = (A & ~Y.mask) | Y.value;","A.value = 0;     A.mask = 0x000000;","A.value = 0;     A.mask = 0x000000;","A.value = X;     A.mask = 0x0000ff;","A.value = X<<8;  A.mask = 0x00ff00;","A = OE_SetNull;  /* EV: R-33326-45252 */",
    "A = OE_SetDflt;  /* EV: R-33326-45252 */","A = OE_Cascade;  /* EV: R-33326-45252 */","A = OE_Restrict; /* EV: R-33326-45252 */","A = OE_None;     /* EV: R-33326-45252 */","A = 0;","A = X;","A = 0;","A = 1;",
    "A = 0;","A.n = 0; A.z = 0;","ASSERT_IS_CREATE; pParse->u1.cr.constraintName.n = 0;","ASSERT_IS_CREATE; pParse->u1.cr.constraintName = X;","sqlite3AddPrimaryKey(pParse,X,R,I,0);","sqlite3CreateIndex(pParse,0,0,0,X,R,0,0,0,0,\n                                       SQLITE_IDXTYPE_UNIQUE);","sqlite3AddCheckConstraint(pParse,E,A.z,B.z);","sqlite3CreateForeignKey(pParse, FA, &T, TA, R);\n    sqlite3DeferForeignKey(pParse, D);",
    "A = 0;","A = OE_Default;","A = X;","A = OE_Default;","A = X;","A = OE_Ignore;","A = OE_Replace;","sqlite3DropTable(pParse, X, 0, E);",
    "A = 1;","A = 0;","sqlite3CreateView(pParse, &X, &Y, &Z, C, S, T, E);","sqlite3DropTable(pParse, X, 1, E);","SelectDest dest = {SRT_Output, 0, 0, 0, 0, 0, 0};\n  if( (pParse->db->mDbFlags & DBFLAG_EncodingFixed)!=0\n   || sqlite3ReadSchema(pParse)==SQLITE_OK\n  ){\n    sqlite3Select(pParse, X, &dest);\n  }\n  sqlite3SelectDelete(pParse->db, X);","A = attachWithToSelect(pParse,X,W);","A = attachWithToSelect(pParse,X,W);","Select *p = A;\n  if( p ){\n    parserDoubleLinkSelect(pParse, p);\n  }",
    "Select *pRhs = Z;\n  Select *pLhs = A;\n  if( pRhs && pRhs->pPrior ){\n    SrcList *pFrom;\n    Token x;\n    x.n = 0;\n    parserDoubleLinkSelect(pParse, pRhs);\n    pFrom = sqlite3SrcListAppendFromTerm(pParse,0,0,0,&x,pRhs,0);\n    pRhs = sqlite3SelectNew(pParse,0,pFrom,0,0,0,0,0,0);\n  }\n  if( pRhs ){\n    pRhs->op = (u8)Y;\n    pRhs->pPrior = pLhs;\n    if( ALWAYS(pLhs) ) pLhs->selFlags &= ~(u32)SF_MultiValue;\n    pRhs->selFlags &= ~(u32)SF_MultiValue;\n    if( Y!=TK_ALL ) pParse->hasCompound = 1;\n  }else{\n    sqlite3SelectDelete(pParse->db, pLhs);\n  }\n  A = pRhs;","A = @OP; /*A-overwrites-OP*/","A = TK_ALL;","A = @OP; /*A-overwrites-OP*/","A = sqlite3SelectNew(pParse,W,X,Y,P,Q,Z,D,L);","A = sqlite3SelectNew(pParse,W,X,Y,P,Q,Z,D,L);\n  if( A ){\n    A->pWinDefn = R;\n  }else{\n    sqlite3WindowListDelete(pParse->db, R);\n  }","A = sqlite3SelectNew(pParse,X,0,0,0,0,0,SF_Values,0);","sqlite3MultiValuesEnd(pParse, A);",
    "A = sqlite3MultiValues(pParse, A, Y);","A = sqlite3MultiValues(pParse, A, Y);","A = SF_Distinct;","A = SF_All;","A = 0;","A = 0;","A = sqlite3ExprListAppend(pParse, A, X);\n   if( Y.n>0 ) sqlite3ExprListSetName(pParse, A, &Y, 1);\n   sqlite3ExprListSetSpan(pParse,A,B,Z);","Expr *p = sqlite3Expr(pParse->db, TK_ASTERISK, 0);\n  sqlite3ExprSetErrorOffset(p, (int)(X.z - pParse->zTail));\n  A = sqlite3ExprListAppend(pParse, A, p);",
    "Expr *pRight, *pLeft, *pDot;\n  pRight = sqlite3PExpr(pParse, TK_ASTERISK, 0, 0);\n  sqlite3ExprSetErrorOffset(pRight, (int)(Y.z - pParse->zTail));\n  pLeft = tokenExpr(pParse, TK_ID, X);\n  pDot = sqlite3PExpr(pParse, TK_DOT, pLeft, pRight);\n  A = sqlite3ExprListAppend(pParse,A, pDot);","X = Y;","X.n = 0; X.z = 0;","A = 0;","A = X;\n  sqlite3SrcListShiftJoinType(pParse,A);","if( ALWAYS(A && A->nSrc>0) ) A->a[A->nSrc-1].fg.jointype = (u8)Y;","A = 0;","A = sqlite3SrcListAppendFromTerm(pParse,A,&Y,&D,&Z,0,&N);",
    "A = sqlite3SrcListAppendFromTerm(pParse,A,&Y,&D,&Z,0,&N);\n  sqlite3SrcListIndexedBy(pParse, A, &I);","A = sqlite3SrcListAppendFromTerm(pParse,A,&Y,&D,&Z,0,&N);\n  sqlite3SrcListFuncArgs(pParse, A, E);","A = sqlite3SrcListAppendFromTerm(pParse,A,0,0,&Z,S,&N);","if( A==0 && Z.n==0 && N.pOn==0 && N.pUsing==0 ){\n      A = F;\n    }else if( ALWAYS(F!=0) && F->nSrc==1 ){\n      A = sqlite3SrcListAppendFromTerm(pParse,A,0,0,&Z,0,&N);\n      if( A ){\n        SrcItem *pNew = &A->a[A->nSrc-1];\n        SrcItem *pOld = F->a;\n        assert( pOld->fg.fixedSchema==0 );\n        pNew->zName = pOld->zName;\n        assert( pOld->fg.fixedSchema==0 );\n        if( pOld->fg.isSubquery ){\n          pNew->fg.isSubquery = 1;\n          pNew->u4.pSubq = pOld->u4.pSubq;\n          pOld->u4.pSubq = 0;\n          pOld->fg.isSubquery = 0;\n          assert( pNew->u4.pSubq!=0 && pNew->u4.pSubq->pSelect!=0 );\n          if( (pNew->u4.pSubq->pSelect->selFlags & SF_NestedFrom)!=0 ){\n            pNew->fg.isNestedFrom = 1;\n          }\n        }else{\n          pNew->u4.zDatabase = pOld->u4.zDatabase;\n          pOld->u4.zDatabase = 0;\n        }\n        if( pOld->fg.isTabFunc ){\n          pNew->u1.pFuncArg = pOld->u1.pFuncArg;\n          pOld->u1.pFuncArg = 0;\n          pOld->fg.isTabFunc = 0;\n          pNew->fg.isTabFunc = 1;\n        }\n        pOld->zName = 0;\n      }\n      sqlite3SrcListDelete(pParse->db, F);\n    }else{\n      Select *pSubquery;\n      sqlite3SrcListShiftJoinType(pParse,F);\n      pSubquery = sqlite3SelectNew(pParse,0,F,0,0,0,0,SF_NestedFrom,0);\n      A = sqlite3SrcListAppendFromTerm(pParse,A,0,0,&Z,pSubquery,&N);\n    }","A.z=0; A.n=0;","A = X;","A = sqlite3SrcListAppend(pParse,0,&X,0);\n  if( IN_RENAME_OBJECT && A ) sqlite3RenameTokenMap(pParse, A->a[0].zName, &X);","A = sqlite3SrcListAppend(pParse,0,&X,&Y);\n  if( IN_RENAME_OBJECT && A ) sqlite3RenameTokenMap(pParse, A->a[0].zName, &Y);",
    "A = sqlite3SrcListAppend(pParse,0,&X,0); /*A-overwrites-X*/","A = sqlite3SrcListAppend(pParse,0,&X,&Y); /*A-overwrites-X*/","A = sqlite3SrcListAppend(pParse,0,&X,&Y); /*A-overwrites-X*/\n   if( A ) A->a[0].zAlias = sqlite3NameFromToken(pParse->db, &Z);","A = sqlite3SrcListAppend(pParse,0,&X,0); /*A-overwrites-X*/\n   if( A ) A->a[0].zAlias = sqlite3NameFromToken(pParse->db, &Z);","X = JT_INNER;","X = sqlite3JoinType(pParse,&A,0,0);  /*X-overwrites-A*/","X = sqlite3JoinType(pParse,&A,&B,0); /*X-overwrites-A*/","X = sqlite3JoinType(pParse,&A,&B,&C);/*X-overwrites-A*/",
    "N.pOn = E; N.pUsing = 0;","N.pOn = 0; N.pUsing = L;","N.pOn = 0; N.pUsing = 0;","A.z=0; A.n=0;","A = X;","A.z=0; A.n=1;","A = 0;","A = X;",
    "A = sqlite3ExprListAppend(pParse,A,Y);\n  sqlite3ExprListSetSortOrder(A,Z,X);","A = sqlite3ExprListAppend(pParse,0,Y); /*A-overwrites-Y*/\n  sqlite3ExprListSetSortOrder(A,Z,X);","A = SQLITE_SO_ASC;","A = SQLITE_SO_DESC;","A = SQLITE_SO_UNDEFINED;","A = SQLITE_SO_ASC;","A = SQLITE_SO_DESC;","A = SQLITE_SO_UNDEFINED;",
    "A = 0;","A = X;","A = 0;","A = X;","A = 0;","A = sqlite3PExpr(pParse,TK_LIMIT,X,0);","A = sqlite3PExpr(pParse,TK_LIMIT,X,Y);","A = sqlite3PExpr(pParse,TK_LIMIT,Y,X);",
    "sqlite3SrcListIndexedBy(pParse, X, &I);\n  sqlite3DeleteFrom(pParse,X,W,0,0);","A = 0;","A = X;","A = 0;","A = X;","sqlite3AddReturning(pParse,X); A = 0;","sqlite3AddReturning(pParse,Y); A = X;","sqlite3SrcListIndexedBy(pParse, X, &I);\n  sqlite3ExprListCheckLength(pParse,Y,\"set list\"); \n  if( F ){\n    SrcList *pFromClause = F;\n    if( pFromClause->nSrc>1 ){\n      Select *pSubquery;\n      Token as;\n      pSubquery = sqlite3SelectNew(pParse,0,pFromClause,0,0,0,0,SF_NestedFrom,0);\n      as.n = 0;\n      as.z = 0;\n      pFromClause = sqlite3SrcListAppendFromTerm(pParse,0,0,0,&as,pSubquery,0);\n    }\n    X = sqlite3SrcListAppendList(pParse, X, pFromClause);\n  }\n  sqlite3Update(pParse,X,Y,W,R,0,0,0);",
    "A = sqlite3ExprListAppend(pParse, A, Y);\n  sqlite3ExprListSetName(pParse, A, &X, 1);","A = sqlite3ExprListAppendVector(pParse, A, X, Y);","A = sqlite3ExprListAppend(pParse, 0, Y);\n  sqlite3ExprListSetName(pParse, A, &X, 1);","A = sqlite3ExprListAppendVector(pParse, 0, X, Y);","sqlite3Insert(pParse, X, S, F, R, U);","sqlite3Insert(pParse, X, 0, F, R, 0);","A = 0;","A = 0; sqlite3AddReturning(pParse,X);",
    "A = sqlite3UpsertNew(pParse->db,T,TW,Z,W,N);","A = sqlite3UpsertNew(pParse->db,T,TW,0,0,N);","A = sqlite3UpsertNew(pParse->db,0,0,0,0,0);","A = sqlite3UpsertNew(pParse->db,0,0,Z,W,0);","sqlite3AddReturning(pParse,X);","A = R;","A = OE_Replace;","A = 0;",
    "A = X;","A = sqlite3IdListAppend(pParse,A,&Y);","A = sqlite3IdListAppend(pParse,0,&Y); /*A-overwrites-Y*/","A = X;","A=tokenExpr(pParse,TK_ID,X); /*A-overwrites-X*/","Expr *temp1 = tokenExpr(pParse,TK_ID,X);\n  Expr *temp2 = tokenExpr(pParse,TK_ID,Y);\n  A = sqlite3PExpr(pParse, TK_DOT, temp1, temp2);","Expr *temp1 = tokenExpr(pParse,TK_ID,X);\n  Expr *temp2 = tokenExpr(pParse,TK_ID,Y);\n  Expr *temp3 = tokenExpr(pParse,TK_ID,Z);\n  Expr *temp4 = sqlite3PExpr(pParse, TK_DOT, temp2, temp3);\n  if( IN_RENAME_OBJECT ){\n    sqlite3RenameTokenRemap(pParse, 0, temp1);\n  }\n  A = sqlite3PExpr(pParse, TK_DOT, temp1, temp4);","A=tokenExpr(pParse,@X,X); /*A-overwrites-X*/",
    "A=tokenExpr(pParse,@X,X); /*A-overwrites-X*/","A = sqlite3ExprAlloc(pParse->db, TK_INTEGER, &X, 1);\n  if( A ) A->w.iOfst = (int)(X.z - pParse->zTail);","if( !(X.z[0]=='#' && sqlite3Isdigit(X.z[1])) ){\n    u32 n = X.n;\n    A = tokenExpr(pParse, TK_VARIABLE, X);\n    sqlite3ExprAssignVarNumber(pParse, A, n);\n  }else{\n    /* When doing a nested parse, one can include terms in an expression\n    ** that look like this:   #1 #2 ...  These terms refer to registers\n    ** in the virtual machine.  #N is the N-th register. */\n    Token t = X; /*A-overwrites-X*/\n    assert( t.n>=2 );\n    if( pParse->nested==0 ){\n      parserSyntaxError(pParse, &t);\n      A = 0;\n    }else{\n      A = sqlite3PExpr(pParse, TK_REGISTER, 0, 0);\n      if( A ) sqlite3GetInt32(&t.z[1], &A->iTable);\n    }\n  }","A = sqlite3ExprAddCollateToken(pParse, A, &C, 1);","A = sqlite3ExprAlloc(pParse->db, TK_CAST, &T, 1);\n  sqlite3ExprAttachSubtrees(pParse->db, A, E, 0);","A = sqlite3ExprFunction(pParse, Y, &X, D);","A = sqlite3ExprFunction(pParse, Y, &X, D);\n  sqlite3ExprAddFunctionOrderBy(pParse, A, O);","A = sqlite3ExprFunction(pParse, 0, &X, 0);",
    "A = sqlite3ExprFunction(pParse, Y, &X, D);\n  sqlite3WindowAttach(pParse, A, Z);","A = sqlite3ExprFunction(pParse, Y, &X, D);\n  sqlite3WindowAttach(pParse, A, Z);\n  sqlite3ExprAddFunctionOrderBy(pParse, A, O);","A = sqlite3ExprFunction(pParse, 0, &X, 0);\n  sqlite3WindowAttach(pParse, A, Z);","A = sqlite3ExprFunction(pParse, 0, &OP, 0);","ExprList *pList = sqlite3ExprListAppend(pParse, X, Y);\n  A = sqlite3PExpr(pParse, TK_VECTOR, 0, 0);\n  if( A ){\n    A->x.pList = pList;\n    if( ALWAYS(pList->nExpr) ){\n      A->flags |= pList->a[0].pExpr->flags & EP_Propagate;\n    }\n  }else{\n    sqlite3ExprListDelete(pParse->db, pList);\n  }","A=sqlite3ExprAnd(pParse,A,Y);","A=sqlite3PExpr(pParse,@OP,A,Y);","A=sqlite3PExpr(pParse,@OP,A,Y);",
    "A=sqlite3PExpr(pParse,@OP,A,Y);","A=sqlite3PExpr(pParse,@OP,A,Y);","A=sqlite3PExpr(pParse,@OP,A,Y);","A=sqlite3PExpr(pParse,@OP,A,Y);","A=sqlite3PExpr(pParse,@OP,A,Y);","A=X; A.n|=0x80000000; /*A-overwrite-X*/","ExprList *pList;\n  int bNot = OP.n & 0x80000000;\n  OP.n &= 0x7fffffff;\n  pList = sqlite3ExprListAppend(pParse,0, Y);\n  pList = sqlite3ExprListAppend(pParse,pList, A);\n  A = sqlite3ExprFunction(pParse, pList, &OP, 0);\n  if( bNot ) A = sqlite3PExpr(pParse, TK_NOT, A, 0);\n  if( A ) A->flags |= EP_InfixFunc;","ExprList *pList;\n  int bNot = OP.n & 0x80000000;\n  OP.n &= 0x7fffffff;\n  pList = sqlite3ExprListAppend(pParse,0, Y);\n  pList = sqlite3ExprListAppend(pParse,pList, A);\n  pList = sqlite3ExprListAppend(pParse,pList, E);\n  A = sqlite3ExprFunction(pParse, pList, &OP, 0);\n  if( bNot ) A = sqlite3PExpr(pParse, TK_NOT, A, 0);\n  if( A ) A->flags |= EP_InfixFunc;",
    "A = sqlite3PExpr(pParse,@E,A,0);","A = sqlite3PExpr(pParse,TK_NOTNULL,A,0);","A = sqlite3PExpr(pParse,TK_IS,A,Y);\n  binaryToUnaryIfNull(pParse, Y, A, TK_ISNULL);","A = sqlite3PExpr(pParse,TK_ISNOT,A,Y);\n  binaryToUnaryIfNull(pParse, Y, A, TK_NOTNULL);","A = sqlite3PExpr(pParse,TK_IS,A,Y);\n  binaryToUnaryIfNull(pParse, Y, A, TK_ISNULL);","A = sqlite3PExpr(pParse,TK_ISNOT,A,Y);\n  binaryToUnaryIfNull(pParse, Y, A, TK_NOTNULL);","A = sqlite3PExpr(pParse, @B, X, 0);/*A-overwrites-B*/","A = sqlite3PExpr(pParse, @B, X, 0);/*A-overwrites-B*/",
    "Expr *p = X;\n  u8 op = @B + (TK_UPLUS-TK_PLUS);\n  assert( TK_UPLUS>TK_PLUS );\n  assert( TK_UMINUS == TK_MINUS + (TK_UPLUS - TK_PLUS) );\n  if( p && p->op==TK_UPLUS ){\n    p->op = op;\n    A = p;\n  }else{\n    A = sqlite3PExpr(pParse, op, p, 0);\n    /*A-overwrites-B*/\n  }","ExprList *pList = sqlite3ExprListAppend(pParse, 0, B);\n  pList = sqlite3ExprListAppend(pParse, pList, D);\n  A = sqlite3ExprFunction(pParse, pList, &C, 0);","A = 0;","A = 1;","ExprList *pList = sqlite3ExprListAppend(pParse,0, X);\n  pList = sqlite3ExprListAppend(pParse,pList, Y);\n  A = sqlite3PExpr(pParse, TK_BETWEEN, A, 0);\n  if( A ){\n    A->x.pList = pList;\n  }else{\n    sqlite3ExprListDelete(pParse->db, pList);\n  } \n  if( N ) A = sqlite3PExpr(pParse, TK_NOT, A, 0);","A = 0;","A = 1;","if( Y==0 ){\n      /* Expressions of the form\n      **\n      **      expr1 IN ()\n      **      expr1 NOT IN ()\n      **\n      ** simplify to constants 0 (false) and 1 (true), respectively.\n      **\n      ** Except, do not apply this optimization if expr1 contains a function\n      ** because that function might be an aggregate (we don't know yet whether\n      ** it is or not) and if it is an aggregate, that could change the meaning\n      ** of the whole query.\n      */\n      Expr *pB = sqlite3Expr(pParse->db, TK_STRING, N ? \"true\" : \"false\");\n      if( pB ) sqlite3ExprIdToTrueFalse(pB);\n      if( !ExprHasProperty(A, EP_HasFunc) ){\n        sqlite3ExprUnmapAndDelete(pParse, A);\n        A = pB;\n      }else{\n        A = sqlite3PExpr(pParse, N ? TK_OR : TK_AND, pB, A);\n      }\n    }else{\n      Expr *pRHS = Y->a[0].pExpr;\n      if( Y->nExpr==1 && sqlite3ExprIsConstant(pParse,pRHS) && A->op!=TK_VECTOR ){\n        Y->a[0].pExpr = 0;\n        sqlite3ExprListDelete(pParse->db, Y);\n        pRHS = sqlite3PExpr(pParse, TK_UPLUS, pRHS, 0);\n        A = sqlite3PExpr(pParse, TK_EQ, A, pRHS);\n      }else if( Y->nExpr==1 && pRHS->op==TK_SELECT ){\n        A = sqlite3PExpr(pParse, TK_IN, A, 0);\n        sqlite3PExprAddSelect(pParse, A, pRHS->x.pSelect);\n        pRHS->x.pSelect = 0;\n        sqlite3ExprListDelete(pParse->db, Y);\n      }else{\n        A = sqlite3PExpr(pParse, TK_IN, A, 0);\n        if( A==0 ){\n          sqlite3ExprListDelete(pParse->db, Y);\n        }else if( A->pLeft->op==TK_VECTOR ){\n          int nExpr = A->pLeft->x.pList->nExpr;\n          Select *pSelectRHS = sqlite3ExprListToValues(pParse, nExpr, Y);\n          if( pSelectRHS ){\n            parserDoubleLinkSelect(pParse, pSelectRHS);\n            sqlite3PExprAddSelect(pParse, A, pSelectRHS);\n          }\n        }else{\n          A->x.pList = Y;\n          sqlite3ExprSetHeightAndFlags(pParse, A);\n        }\n      }\n      if( N ) A = sqlite3PExpr(pParse, TK_NOT, A, 0);\n    }",
    "A = sqlite3PExpr(pParse, TK_SELECT, 0, 0);\n    sqlite3PExprAddSelect(pParse, A, X);","A = sqlite3PExpr(pParse, TK_IN, A, 0);\n    sqlite3PExprAddSelect(pParse, A, Y);\n    if( N ) A = sqlite3PExpr(pParse, TK_NOT, A, 0);","SrcList *pSrc = sqlite3SrcListAppend(pParse, 0,&Y,&Z);\n    Select *pSelect = sqlite3SelectNew(pParse, 0,pSrc,0,0,0,0,0,0);\n    if( E )  sqlite3SrcListFuncArgs(pParse, pSelect ? pSrc : 0, E);\n    A = sqlite3PExpr(pParse, TK_IN, A, 0);\n    sqlite3PExprAddSelect(pParse, A, pSelect);\n    if( N ) A = sqlite3PExpr(pParse, TK_NOT, A, 0);","Expr *p;\n    p = A = sqlite3PExpr(pParse, TK_EXISTS, 0, 0);\n    sqlite3PExprAddSelect(pParse, p, Y);","A = sqlite3PExpr(pParse, TK_CASE, X, 0);\n  if( A ){\n    A->x.pList = Z ? sqlite3ExprListAppend(pParse,Y,Z) : Y;\n    sqlite3ExprSetHeightAndFlags(pParse, A);\n  }else{\n    sqlite3ExprListDelete(pParse->db, Y);\n    sqlite3ExprDelete(pParse->db, Z);\n  }","A = sqlite3ExprListAppend(pParse,A, Y);\n  A = sqlite3ExprListAppend(pParse,A, Z);","A = sqlite3ExprListAppend(pParse,0, Y);\n  A = sqlite3ExprListAppend(pParse,A, Z);","A = X;",
    "A = 0;","A = 0;","A = 0;","A = sqlite3ExprListAppend(pParse,A,Y);","A = sqlite3ExprListAppend(pParse,0,Y); /*A-overwrites-Y*/","A = 0;","A = X;","sqlite3CreateIndex(pParse, &X, &D, \n                     sqlite3SrcListAppend(pParse,0,&Y,0), Z, U,\n                      &S, W, SQLITE_SO_ASC, NE, SQLITE_IDXTYPE_APPDEF);\n  if( IN_RENAME_OBJECT && pParse->pNewIndex ){\n    sqlite3RenameTokenMap(pParse, pParse->pNewIndex->zName, &Y);\n  }",
    "A = OE_Abort;","A = OE_None;","A = 0;","A = X;","A = parserAddExprIdListTerm(pParse, A, &Y, C, Z);","A = parserAddExprIdListTerm(pParse, 0, &Y, C, Z); /*A-overwrites-Y*/","C = 0;","C = 1;",
    "sqlite3DropIndex(pParse, X, E);","sqlite3Vacuum(pParse,0,Y);","sqlite3Vacuum(pParse,&X,Y);","A = X;","A = 0;","sqlite3Pragma(pParse,&X,&Z,0,0);","sqlite3Pragma(pParse,&X,&Z,&Y,0);","sqlite3Pragma(pParse,&X,&Z,&Y,0);",
    "sqlite3Pragma(pParse,&X,&Z,&Y,1);","sqlite3Pragma(pParse,&X,&Z,&Y,1);","A = X;","A = X;","Token all;\n  all.z = A.z;\n  all.n = (int)(Z.z - A.z) + Z.n;\n  sqlite3FinishTrigger(pParse, S, &all);","sqlite3BeginTrigger(pParse, &B, &Z, C, D.a, D.b, E, G, T, NOERR);\n  A = (Z.n==0?B:Z); /*A-overwrites-T*/\n#ifdef SQLITE_DEBUG\n  assert( pParse->isCreate ); /* Set by createkw reduce action */\n  pParse->isCreate = 0;       /* But, should not be set for CREATE TRIGGER */\n#endif","A = @X; /*A-overwrites-X*/","A = TK_INSTEAD;",
    "A = TK_BEFORE;","A.a = @X; /*A-overwrites-X*/ A.b = 0;","A.a = @X; /*A-overwrites-X*/ A.b = 0;","A.a = TK_UPDATE; A.b = X;","A = 0;","A = X;","assert( A!=0 );\n  A->pLast->pNext = X;\n  A->pLast = X;","assert( A!=0 );\n  A->pLast = A;",
    "A = X;\n  sqlite3ErrorMsg(pParse, \n        \"qualified table names are not allowed on INSERT, UPDATE, and DELETE \"\n        \"statements within triggers\");","sqlite3ErrorMsg(pParse,\n        \"the INDEXED BY clause is not allowed on UPDATE or DELETE statements \"\n        \"within triggers\");","sqlite3ErrorMsg(pParse,\n        \"the NOT INDEXED clause is not allowed on UPDATE or DELETE statements \"\n        \"within triggers\");","A = sqlite3TriggerUpdateStep(pParse, &X, F, Y, Z, R, B.z, E);","A = sqlite3TriggerInsertStep(pParse,&X,F,S,R,U,B,Z);/*A-overwrites-R*/","A = sqlite3TriggerDeleteStep(pParse, &X, Y, B.z, E);","A = sqlite3TriggerSelectStep(pParse->db, X, B, E); /*A-overwrites-X*/","A = sqlite3PExpr(pParse, TK_RAISE, 0, 0); \n  if( A ){\n    A->affExpr = OE_Ignore;\n  }",
    "A = sqlite3PExpr(pParse, TK_RAISE, Z, 0);\n  if( A ) {\n    A->affExpr = (char)T;\n  }","A = OE_Rollback;","A = OE_Abort;","A = OE_Fail;","sqlite3DropTrigger(pParse,X,NOERR);","sqlite3Attach(pParse, F, D, K);","sqlite3Detach(pParse, D);","A = 0;",
    "A = X;","sqlite3Reindex(pParse, 0, 0);","sqlite3Reindex(pParse, &X, &Y);","sqlite3Analyze(pParse, 0, 0);","sqlite3Analyze(pParse, &X, &Y);","sqlite3AlterRenameTable(pParse,X,&Z);","Y.n = (int)(pParse->sLastToken.z-Y.z) + pParse->sLastToken.n;\n  sqlite3AlterFinishAddColumn(pParse, &Y);","sqlite3AlterDropColumn(pParse, X, &Y);",
    "disableLookaside(pParse);\n  sqlite3AlterBeginAddColumn(pParse, X);","sqlite3AlterRenameColumn(pParse, X, &Y, &Z);","sqlite3VtabFinishParse(pParse,0);","sqlite3VtabFinishParse(pParse,&X);","sqlite3VtabBeginParse(pParse, &X, &Y, &Z, E);","sqlite3VtabArgInit(pParse);","sqlite3VtabArgExtend(pParse,&X);","sqlite3VtabArgExtend(pParse,&X);",
    "sqlite3VtabArgExtend(pParse,&X);","sqlite3WithPush(pParse, W, 1);","sqlite3WithPush(pParse, W, 1);","A = M10d_Any;","A = M10d_Yes;","A = M10d_No;","A = sqlite3CteNew(pParse, &X, Y, Z, M); /*A-overwrites-X*/","pParse->bHasWith = 1;",
    "A = sqlite3WithAdd(pParse, 0, X); /*A-overwrites-X*/","A = sqlite3WithAdd(pParse, A, X);","assert( Z!=0 );\n  sqlite3WindowChain(pParse, Z, Y);\n  Z->pNextWin = Y;\n  A = Z;","if( ALWAYS(Y) ){\n    Y->zName = sqlite3DbStrNDup(pParse->db, X.z, X.n);\n  }\n  A = Y;","A = sqlite3WindowAssemble(pParse, Z, X, Y, 0);","A = sqlite3WindowAssemble(pParse, Z, X, Y, &W);","A = sqlite3WindowAssemble(pParse, Z, 0, Y, 0);","A = sqlite3WindowAssemble(pParse, Z, 0, Y, &W);",
    "A = sqlite3WindowAssemble(pParse, Z, 0, 0, &W);","A = sqlite3WindowAlloc(pParse, 0, TK_UNBOUNDED, 0, TK_CURRENT, 0, 0);","A = sqlite3WindowAlloc(pParse, X, Y.eType, Y.pExpr, TK_CURRENT, 0, Z);","A = sqlite3WindowAlloc(pParse, X, Y.eType, Y.pExpr, Z.eType, Z.pExpr, W);","A = @X; /*A-overwrites-X*/","A = X;","A.eType = @X; A.pExpr = 0;","A = X;",
    "A.eType = @X; A.pExpr = 0;","A.eType = @Y; A.pExpr = X;","A.eType = @X; A.pExpr = 0;","A = 0;","A = X;","A = @X; /*A-overwrites-X*/","A = @X; /*A-overwrites-X*/","A = @X; /*A-overwrites-X*/",
    "A = B;","if( O ){\n    O->pFilter = F;\n  }else{\n    sqlite3ExprDelete(pParse->db, F);\n  }\n  A = O;","A = O;","A = (Window*)sqlite3DbMallocZero(pParse->db, sizeof(Window));\n  if( A ){\n    A->eFrmType = TK_FILTER;\n    A->pFilter = F;\n  }else{\n    sqlite3ExprDelete(pParse->db, F);\n  }","A = Z;\n  assert( A!=0 );","A = (Window*)sqlite3DbMallocZero(pParse->db, sizeof(Window));\n  if( A ){\n    A->zName = sqlite3DbStrNDup(pParse->db, Z.z, Z.n);\n  }","A = X;","A=tokenExpr(pParse,@X,X);\n  sqlite3DequoteNumber(pParse, A);",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "",
];

