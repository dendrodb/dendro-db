//! 规则元数据（gram.y 规则区机械提取，勿手改）：规则号常量、规则文本、C 动作。
//! 编号 = bison 用户规则号 1..YYNRULES（yyr1[1..] 交叉校验）。

#![allow(clippy::all)]

pub const R_parse_toplevel_1: i32 = 1;
pub const R_parse_toplevel_2: i32 = 2;
pub const R_parse_toplevel_3: i32 = 3;
pub const R_parse_toplevel_4: i32 = 4;
pub const R_parse_toplevel_5: i32 = 5;
pub const R_parse_toplevel_6: i32 = 6;
pub const R_stmtmulti_1: i32 = 7;
pub const R_stmtmulti_2: i32 = 8;
pub const R_toplevel_stmt_1: i32 = 9;
pub const R_toplevel_stmt_2: i32 = 10;
pub const R_stmt_1: i32 = 11;
pub const R_stmt_2: i32 = 12;
pub const R_stmt_3: i32 = 13;
pub const R_stmt_4: i32 = 14;
pub const R_stmt_5: i32 = 15;
pub const R_stmt_6: i32 = 16;
pub const R_stmt_7: i32 = 17;
pub const R_stmt_8: i32 = 18;
pub const R_stmt_9: i32 = 19;
pub const R_stmt_10: i32 = 20;
pub const R_stmt_11: i32 = 21;
pub const R_stmt_12: i32 = 22;
pub const R_stmt_13: i32 = 23;
pub const R_stmt_14: i32 = 24;
pub const R_stmt_15: i32 = 25;
pub const R_stmt_16: i32 = 26;
pub const R_stmt_17: i32 = 27;
pub const R_stmt_18: i32 = 28;
pub const R_stmt_19: i32 = 29;
pub const R_stmt_20: i32 = 30;
pub const R_stmt_21: i32 = 31;
pub const R_stmt_22: i32 = 32;
pub const R_stmt_23: i32 = 33;
pub const R_stmt_24: i32 = 34;
pub const R_stmt_25: i32 = 35;
pub const R_stmt_26: i32 = 36;
pub const R_stmt_27: i32 = 37;
pub const R_stmt_28: i32 = 38;
pub const R_stmt_29: i32 = 39;
pub const R_stmt_30: i32 = 40;
pub const R_stmt_31: i32 = 41;
pub const R_stmt_32: i32 = 42;
pub const R_stmt_33: i32 = 43;
pub const R_stmt_34: i32 = 44;
pub const R_stmt_35: i32 = 45;
pub const R_stmt_36: i32 = 46;
pub const R_stmt_37: i32 = 47;
pub const R_stmt_38: i32 = 48;
pub const R_stmt_39: i32 = 49;
pub const R_stmt_40: i32 = 50;
pub const R_stmt_41: i32 = 51;
pub const R_stmt_42: i32 = 52;
pub const R_stmt_43: i32 = 53;
pub const R_stmt_44: i32 = 54;
pub const R_stmt_45: i32 = 55;
pub const R_stmt_46: i32 = 56;
pub const R_stmt_47: i32 = 57;
pub const R_stmt_48: i32 = 58;
pub const R_stmt_49: i32 = 59;
pub const R_stmt_50: i32 = 60;
pub const R_stmt_51: i32 = 61;
pub const R_stmt_52: i32 = 62;
pub const R_stmt_53: i32 = 63;
pub const R_stmt_54: i32 = 64;
pub const R_stmt_55: i32 = 65;
pub const R_stmt_56: i32 = 66;
pub const R_stmt_57: i32 = 67;
pub const R_stmt_58: i32 = 68;
pub const R_stmt_59: i32 = 69;
pub const R_stmt_60: i32 = 70;
pub const R_stmt_61: i32 = 71;
pub const R_stmt_62: i32 = 72;
pub const R_stmt_63: i32 = 73;
pub const R_stmt_64: i32 = 74;
pub const R_stmt_65: i32 = 75;
pub const R_stmt_66: i32 = 76;
pub const R_stmt_67: i32 = 77;
pub const R_stmt_68: i32 = 78;
pub const R_stmt_69: i32 = 79;
pub const R_stmt_70: i32 = 80;
pub const R_stmt_71: i32 = 81;
pub const R_stmt_72: i32 = 82;
pub const R_stmt_73: i32 = 83;
pub const R_stmt_74: i32 = 84;
pub const R_stmt_75: i32 = 85;
pub const R_stmt_76: i32 = 86;
pub const R_stmt_77: i32 = 87;
pub const R_stmt_78: i32 = 88;
pub const R_stmt_79: i32 = 89;
pub const R_stmt_80: i32 = 90;
pub const R_stmt_81: i32 = 91;
pub const R_stmt_82: i32 = 92;
pub const R_stmt_83: i32 = 93;
pub const R_stmt_84: i32 = 94;
pub const R_stmt_85: i32 = 95;
pub const R_stmt_86: i32 = 96;
pub const R_stmt_87: i32 = 97;
pub const R_stmt_88: i32 = 98;
pub const R_stmt_89: i32 = 99;
pub const R_stmt_90: i32 = 100;
pub const R_stmt_91: i32 = 101;
pub const R_stmt_92: i32 = 102;
pub const R_stmt_93: i32 = 103;
pub const R_stmt_94: i32 = 104;
pub const R_stmt_95: i32 = 105;
pub const R_stmt_96: i32 = 106;
pub const R_stmt_97: i32 = 107;
pub const R_stmt_98: i32 = 108;
pub const R_stmt_99: i32 = 109;
pub const R_stmt_100: i32 = 110;
pub const R_stmt_101: i32 = 111;
pub const R_stmt_102: i32 = 112;
pub const R_stmt_103: i32 = 113;
pub const R_stmt_104: i32 = 114;
pub const R_stmt_105: i32 = 115;
pub const R_stmt_106: i32 = 116;
pub const R_stmt_107: i32 = 117;
pub const R_stmt_108: i32 = 118;
pub const R_stmt_109: i32 = 119;
pub const R_stmt_110: i32 = 120;
pub const R_stmt_111: i32 = 121;
pub const R_stmt_112: i32 = 122;
pub const R_stmt_113: i32 = 123;
pub const R_stmt_114: i32 = 124;
pub const R_stmt_115: i32 = 125;
pub const R_stmt_116: i32 = 126;
pub const R_stmt_117: i32 = 127;
pub const R_stmt_118: i32 = 128;
pub const R_stmt_119: i32 = 129;
pub const R_stmt_120: i32 = 130;
pub const R_stmt_121: i32 = 131;
pub const R_stmt_122: i32 = 132;
pub const R_stmt_123: i32 = 133;
pub const R_stmt_124: i32 = 134;
pub const R_stmt_125: i32 = 135;
pub const R_opt_single_name_1: i32 = 136;
pub const R_opt_single_name_2: i32 = 137;
pub const R_opt_qualified_name_1: i32 = 138;
pub const R_opt_qualified_name_2: i32 = 139;
pub const R_opt_concurrently_1: i32 = 140;
pub const R_opt_concurrently_2: i32 = 141;
pub const R_opt_drop_behavior_1: i32 = 142;
pub const R_opt_drop_behavior_2: i32 = 143;
pub const R_opt_drop_behavior_3: i32 = 144;
pub const R_CallStmt_1: i32 = 145;
pub const R_CreateRoleStmt_1: i32 = 146;
pub const R_opt_with_1: i32 = 147;
pub const R_opt_with_2: i32 = 148;
pub const R_opt_with_3: i32 = 149;
pub const R_OptRoleList_1: i32 = 150;
pub const R_OptRoleList_2: i32 = 151;
pub const R_AlterOptRoleList_1: i32 = 152;
pub const R_AlterOptRoleList_2: i32 = 153;
pub const R_AlterOptRoleElem_1: i32 = 154;
pub const R_AlterOptRoleElem_2: i32 = 155;
pub const R_AlterOptRoleElem_3: i32 = 156;
pub const R_AlterOptRoleElem_4: i32 = 157;
pub const R_AlterOptRoleElem_5: i32 = 158;
pub const R_AlterOptRoleElem_6: i32 = 159;
pub const R_AlterOptRoleElem_7: i32 = 160;
pub const R_AlterOptRoleElem_8: i32 = 161;
pub const R_AlterOptRoleElem_9: i32 = 162;
pub const R_CreateOptRoleElem_1: i32 = 163;
pub const R_CreateOptRoleElem_2: i32 = 164;
pub const R_CreateOptRoleElem_3: i32 = 165;
pub const R_CreateOptRoleElem_4: i32 = 166;
pub const R_CreateOptRoleElem_5: i32 = 167;
pub const R_CreateOptRoleElem_6: i32 = 168;
pub const R_CreateUserStmt_1: i32 = 169;
pub const R_AlterRoleStmt_1: i32 = 170;
pub const R_AlterRoleStmt_2: i32 = 171;
pub const R_opt_in_database_1: i32 = 172;
pub const R_opt_in_database_2: i32 = 173;
pub const R_AlterRoleSetStmt_1: i32 = 174;
pub const R_AlterRoleSetStmt_2: i32 = 175;
pub const R_AlterRoleSetStmt_3: i32 = 176;
pub const R_AlterRoleSetStmt_4: i32 = 177;
pub const R_DropRoleStmt_1: i32 = 178;
pub const R_DropRoleStmt_2: i32 = 179;
pub const R_DropRoleStmt_3: i32 = 180;
pub const R_DropRoleStmt_4: i32 = 181;
pub const R_DropRoleStmt_5: i32 = 182;
pub const R_DropRoleStmt_6: i32 = 183;
pub const R_CreateGroupStmt_1: i32 = 184;
pub const R_AlterGroupStmt_1: i32 = 185;
pub const R_add_drop_1: i32 = 186;
pub const R_add_drop_2: i32 = 187;
pub const R_CreateSchemaStmt_1: i32 = 188;
pub const R_CreateSchemaStmt_2: i32 = 189;
pub const R_CreateSchemaStmt_3: i32 = 190;
pub const R_CreateSchemaStmt_4: i32 = 191;
pub const R_OptSchemaEltList_1: i32 = 192;
pub const R_OptSchemaEltList_2: i32 = 193;
pub const R_schema_stmt_1: i32 = 194;
pub const R_schema_stmt_2: i32 = 195;
pub const R_schema_stmt_3: i32 = 196;
pub const R_schema_stmt_4: i32 = 197;
pub const R_schema_stmt_5: i32 = 198;
pub const R_schema_stmt_6: i32 = 199;
pub const R_VariableSetStmt_1: i32 = 200;
pub const R_VariableSetStmt_2: i32 = 201;
pub const R_VariableSetStmt_3: i32 = 202;
pub const R_set_rest_1: i32 = 203;
pub const R_set_rest_2: i32 = 204;
pub const R_set_rest_3: i32 = 205;
pub const R_generic_set_1: i32 = 206;
pub const R_generic_set_2: i32 = 207;
pub const R_generic_set_3: i32 = 208;
pub const R_generic_set_4: i32 = 209;
pub const R_set_rest_more_1: i32 = 210;
pub const R_set_rest_more_2: i32 = 211;
pub const R_set_rest_more_3: i32 = 212;
pub const R_set_rest_more_4: i32 = 213;
pub const R_set_rest_more_5: i32 = 214;
pub const R_set_rest_more_6: i32 = 215;
pub const R_set_rest_more_7: i32 = 216;
pub const R_set_rest_more_8: i32 = 217;
pub const R_set_rest_more_9: i32 = 218;
pub const R_set_rest_more_10: i32 = 219;
pub const R_set_rest_more_11: i32 = 220;
pub const R_var_name_1: i32 = 221;
pub const R_var_name_2: i32 = 222;
pub const R_var_list_1: i32 = 223;
pub const R_var_list_2: i32 = 224;
pub const R_var_value_1: i32 = 225;
pub const R_var_value_2: i32 = 226;
pub const R_iso_level_1: i32 = 227;
pub const R_iso_level_2: i32 = 228;
pub const R_iso_level_3: i32 = 229;
pub const R_iso_level_4: i32 = 230;
pub const R_opt_boolean_or_string_1: i32 = 231;
pub const R_opt_boolean_or_string_2: i32 = 232;
pub const R_opt_boolean_or_string_3: i32 = 233;
pub const R_opt_boolean_or_string_4: i32 = 234;
pub const R_zone_value_1: i32 = 235;
pub const R_zone_value_2: i32 = 236;
pub const R_zone_value_3: i32 = 237;
pub const R_zone_value_4: i32 = 238;
pub const R_zone_value_5: i32 = 239;
pub const R_zone_value_6: i32 = 240;
pub const R_zone_value_7: i32 = 241;
pub const R_opt_encoding_1: i32 = 242;
pub const R_opt_encoding_2: i32 = 243;
pub const R_opt_encoding_3: i32 = 244;
pub const R_NonReservedWord_or_Sconst_1: i32 = 245;
pub const R_NonReservedWord_or_Sconst_2: i32 = 246;
pub const R_VariableResetStmt_1: i32 = 247;
pub const R_reset_rest_1: i32 = 248;
pub const R_reset_rest_2: i32 = 249;
pub const R_reset_rest_3: i32 = 250;
pub const R_reset_rest_4: i32 = 251;
pub const R_generic_reset_1: i32 = 252;
pub const R_generic_reset_2: i32 = 253;
pub const R_SetResetClause_1: i32 = 254;
pub const R_SetResetClause_2: i32 = 255;
pub const R_FunctionSetResetClause_1: i32 = 256;
pub const R_FunctionSetResetClause_2: i32 = 257;
pub const R_VariableShowStmt_1: i32 = 258;
pub const R_VariableShowStmt_2: i32 = 259;
pub const R_VariableShowStmt_3: i32 = 260;
pub const R_VariableShowStmt_4: i32 = 261;
pub const R_VariableShowStmt_5: i32 = 262;
pub const R_ConstraintsSetStmt_1: i32 = 263;
pub const R_constraints_set_list_1: i32 = 264;
pub const R_constraints_set_list_2: i32 = 265;
pub const R_constraints_set_mode_1: i32 = 266;
pub const R_constraints_set_mode_2: i32 = 267;
pub const R_CheckPointStmt_1: i32 = 268;
pub const R_DiscardStmt_1: i32 = 269;
pub const R_DiscardStmt_2: i32 = 270;
pub const R_DiscardStmt_3: i32 = 271;
pub const R_DiscardStmt_4: i32 = 272;
pub const R_DiscardStmt_5: i32 = 273;
pub const R_AlterTableStmt_1: i32 = 274;
pub const R_AlterTableStmt_2: i32 = 275;
pub const R_AlterTableStmt_3: i32 = 276;
pub const R_AlterTableStmt_4: i32 = 277;
pub const R_AlterTableStmt_5: i32 = 278;
pub const R_AlterTableStmt_6: i32 = 279;
pub const R_AlterTableStmt_7: i32 = 280;
pub const R_AlterTableStmt_8: i32 = 281;
pub const R_AlterTableStmt_9: i32 = 282;
pub const R_AlterTableStmt_10: i32 = 283;
pub const R_AlterTableStmt_11: i32 = 284;
pub const R_AlterTableStmt_12: i32 = 285;
pub const R_AlterTableStmt_13: i32 = 286;
pub const R_AlterTableStmt_14: i32 = 287;
pub const R_AlterTableStmt_15: i32 = 288;
pub const R_AlterTableStmt_16: i32 = 289;
pub const R_AlterTableStmt_17: i32 = 290;
pub const R_AlterTableStmt_18: i32 = 291;
pub const R_AlterTableStmt_19: i32 = 292;
pub const R_AlterTableStmt_20: i32 = 293;
pub const R_AlterTableStmt_21: i32 = 294;
pub const R_alter_table_cmds_1: i32 = 295;
pub const R_alter_table_cmds_2: i32 = 296;
pub const R_partition_cmd_1: i32 = 297;
pub const R_partition_cmd_2: i32 = 298;
pub const R_partition_cmd_3: i32 = 299;
pub const R_index_partition_cmd_1: i32 = 300;
pub const R_alter_table_cmd_1: i32 = 301;
pub const R_alter_table_cmd_2: i32 = 302;
pub const R_alter_table_cmd_3: i32 = 303;
pub const R_alter_table_cmd_4: i32 = 304;
pub const R_alter_table_cmd_5: i32 = 305;
pub const R_alter_table_cmd_6: i32 = 306;
pub const R_alter_table_cmd_7: i32 = 307;
pub const R_alter_table_cmd_8: i32 = 308;
pub const R_alter_table_cmd_9: i32 = 309;
pub const R_alter_table_cmd_10: i32 = 310;
pub const R_alter_table_cmd_11: i32 = 311;
pub const R_alter_table_cmd_12: i32 = 312;
pub const R_alter_table_cmd_13: i32 = 313;
pub const R_alter_table_cmd_14: i32 = 314;
pub const R_alter_table_cmd_15: i32 = 315;
pub const R_alter_table_cmd_16: i32 = 316;
pub const R_alter_table_cmd_17: i32 = 317;
pub const R_alter_table_cmd_18: i32 = 318;
pub const R_alter_table_cmd_19: i32 = 319;
pub const R_alter_table_cmd_20: i32 = 320;
pub const R_alter_table_cmd_21: i32 = 321;
pub const R_alter_table_cmd_22: i32 = 322;
pub const R_alter_table_cmd_23: i32 = 323;
pub const R_alter_table_cmd_24: i32 = 324;
pub const R_alter_table_cmd_25: i32 = 325;
pub const R_alter_table_cmd_26: i32 = 326;
pub const R_alter_table_cmd_27: i32 = 327;
pub const R_alter_table_cmd_28: i32 = 328;
pub const R_alter_table_cmd_29: i32 = 329;
pub const R_alter_table_cmd_30: i32 = 330;
pub const R_alter_table_cmd_31: i32 = 331;
pub const R_alter_table_cmd_32: i32 = 332;
pub const R_alter_table_cmd_33: i32 = 333;
pub const R_alter_table_cmd_34: i32 = 334;
pub const R_alter_table_cmd_35: i32 = 335;
pub const R_alter_table_cmd_36: i32 = 336;
pub const R_alter_table_cmd_37: i32 = 337;
pub const R_alter_table_cmd_38: i32 = 338;
pub const R_alter_table_cmd_39: i32 = 339;
pub const R_alter_table_cmd_40: i32 = 340;
pub const R_alter_table_cmd_41: i32 = 341;
pub const R_alter_table_cmd_42: i32 = 342;
pub const R_alter_table_cmd_43: i32 = 343;
pub const R_alter_table_cmd_44: i32 = 344;
pub const R_alter_table_cmd_45: i32 = 345;
pub const R_alter_table_cmd_46: i32 = 346;
pub const R_alter_table_cmd_47: i32 = 347;
pub const R_alter_table_cmd_48: i32 = 348;
pub const R_alter_table_cmd_49: i32 = 349;
pub const R_alter_table_cmd_50: i32 = 350;
pub const R_alter_table_cmd_51: i32 = 351;
pub const R_alter_table_cmd_52: i32 = 352;
pub const R_alter_table_cmd_53: i32 = 353;
pub const R_alter_table_cmd_54: i32 = 354;
pub const R_alter_table_cmd_55: i32 = 355;
pub const R_alter_table_cmd_56: i32 = 356;
pub const R_alter_table_cmd_57: i32 = 357;
pub const R_alter_table_cmd_58: i32 = 358;
pub const R_alter_table_cmd_59: i32 = 359;
pub const R_alter_table_cmd_60: i32 = 360;
pub const R_alter_column_default_1: i32 = 361;
pub const R_alter_column_default_2: i32 = 362;
pub const R_opt_collate_clause_1: i32 = 363;
pub const R_opt_collate_clause_2: i32 = 364;
pub const R_alter_using_1: i32 = 365;
pub const R_alter_using_2: i32 = 366;
pub const R_replica_identity_1: i32 = 367;
pub const R_replica_identity_2: i32 = 368;
pub const R_replica_identity_3: i32 = 369;
pub const R_replica_identity_4: i32 = 370;
pub const R_reloptions_1: i32 = 371;
pub const R_opt_reloptions_1: i32 = 372;
pub const R_opt_reloptions_2: i32 = 373;
pub const R_reloption_list_1: i32 = 374;
pub const R_reloption_list_2: i32 = 375;
pub const R_reloption_elem_1: i32 = 376;
pub const R_reloption_elem_2: i32 = 377;
pub const R_reloption_elem_3: i32 = 378;
pub const R_reloption_elem_4: i32 = 379;
pub const R_alter_identity_column_option_list_1: i32 = 380;
pub const R_alter_identity_column_option_list_2: i32 = 381;
pub const R_alter_identity_column_option_1: i32 = 382;
pub const R_alter_identity_column_option_2: i32 = 383;
pub const R_alter_identity_column_option_3: i32 = 384;
pub const R_alter_identity_column_option_4: i32 = 385;
pub const R_PartitionBoundSpec_1: i32 = 386;
pub const R_PartitionBoundSpec_2: i32 = 387;
pub const R_PartitionBoundSpec_3: i32 = 388;
pub const R_PartitionBoundSpec_4: i32 = 389;
pub const R_hash_partbound_elem_1: i32 = 390;
pub const R_hash_partbound_1: i32 = 391;
pub const R_hash_partbound_2: i32 = 392;
pub const R_AlterCompositeTypeStmt_1: i32 = 393;
pub const R_alter_type_cmds_1: i32 = 394;
pub const R_alter_type_cmds_2: i32 = 395;
pub const R_alter_type_cmd_1: i32 = 396;
pub const R_alter_type_cmd_2: i32 = 397;
pub const R_alter_type_cmd_3: i32 = 398;
pub const R_alter_type_cmd_4: i32 = 399;
pub const R_ClosePortalStmt_1: i32 = 400;
pub const R_ClosePortalStmt_2: i32 = 401;
pub const R_CopyStmt_1: i32 = 402;
pub const R_CopyStmt_2: i32 = 403;
pub const R_copy_from_1: i32 = 404;
pub const R_copy_from_2: i32 = 405;
pub const R_opt_program_1: i32 = 406;
pub const R_opt_program_2: i32 = 407;
pub const R_copy_file_name_1: i32 = 408;
pub const R_copy_file_name_2: i32 = 409;
pub const R_copy_file_name_3: i32 = 410;
pub const R_copy_options_1: i32 = 411;
pub const R_copy_options_2: i32 = 412;
pub const R_copy_opt_list_1: i32 = 413;
pub const R_copy_opt_list_2: i32 = 414;
pub const R_copy_opt_item_1: i32 = 415;
pub const R_copy_opt_item_2: i32 = 416;
pub const R_copy_opt_item_3: i32 = 417;
pub const R_copy_opt_item_4: i32 = 418;
pub const R_copy_opt_item_5: i32 = 419;
pub const R_copy_opt_item_6: i32 = 420;
pub const R_copy_opt_item_7: i32 = 421;
pub const R_copy_opt_item_8: i32 = 422;
pub const R_copy_opt_item_9: i32 = 423;
pub const R_copy_opt_item_10: i32 = 424;
pub const R_copy_opt_item_11: i32 = 425;
pub const R_copy_opt_item_12: i32 = 426;
pub const R_copy_opt_item_13: i32 = 427;
pub const R_opt_binary_1: i32 = 428;
pub const R_opt_binary_2: i32 = 429;
pub const R_copy_delimiter_1: i32 = 430;
pub const R_copy_delimiter_2: i32 = 431;
pub const R_opt_using_1: i32 = 432;
pub const R_opt_using_2: i32 = 433;
pub const R_copy_generic_opt_list_1: i32 = 434;
pub const R_copy_generic_opt_list_2: i32 = 435;
pub const R_copy_generic_opt_elem_1: i32 = 436;
pub const R_copy_generic_opt_arg_1: i32 = 437;
pub const R_copy_generic_opt_arg_2: i32 = 438;
pub const R_copy_generic_opt_arg_3: i32 = 439;
pub const R_copy_generic_opt_arg_4: i32 = 440;
pub const R_copy_generic_opt_arg_5: i32 = 441;
pub const R_copy_generic_opt_arg_list_1: i32 = 442;
pub const R_copy_generic_opt_arg_list_2: i32 = 443;
pub const R_copy_generic_opt_arg_list_item_1: i32 = 444;
pub const R_CreateStmt_1: i32 = 445;
pub const R_CreateStmt_2: i32 = 446;
pub const R_CreateStmt_3: i32 = 447;
pub const R_CreateStmt_4: i32 = 448;
pub const R_CreateStmt_5: i32 = 449;
pub const R_CreateStmt_6: i32 = 450;
pub const R_OptTemp_1: i32 = 451;
pub const R_OptTemp_2: i32 = 452;
pub const R_OptTemp_3: i32 = 453;
pub const R_OptTemp_4: i32 = 454;
pub const R_OptTemp_5: i32 = 455;
pub const R_OptTemp_6: i32 = 456;
pub const R_OptTemp_7: i32 = 457;
pub const R_OptTemp_8: i32 = 458;
pub const R_OptTableElementList_1: i32 = 459;
pub const R_OptTableElementList_2: i32 = 460;
pub const R_OptTypedTableElementList_1: i32 = 461;
pub const R_OptTypedTableElementList_2: i32 = 462;
pub const R_TableElementList_1: i32 = 463;
pub const R_TableElementList_2: i32 = 464;
pub const R_TypedTableElementList_1: i32 = 465;
pub const R_TypedTableElementList_2: i32 = 466;
pub const R_TableElement_1: i32 = 467;
pub const R_TableElement_2: i32 = 468;
pub const R_TableElement_3: i32 = 469;
pub const R_TypedTableElement_1: i32 = 470;
pub const R_TypedTableElement_2: i32 = 471;
pub const R_columnDef_1: i32 = 472;
pub const R_columnOptions_1: i32 = 473;
pub const R_columnOptions_2: i32 = 474;
pub const R_column_compression_1: i32 = 475;
pub const R_column_compression_2: i32 = 476;
pub const R_opt_column_compression_1: i32 = 477;
pub const R_opt_column_compression_2: i32 = 478;
pub const R_column_storage_1: i32 = 479;
pub const R_column_storage_2: i32 = 480;
pub const R_opt_column_storage_1: i32 = 481;
pub const R_opt_column_storage_2: i32 = 482;
pub const R_ColQualList_1: i32 = 483;
pub const R_ColQualList_2: i32 = 484;
pub const R_ColConstraint_1: i32 = 485;
pub const R_ColConstraint_2: i32 = 486;
pub const R_ColConstraint_3: i32 = 487;
pub const R_ColConstraint_4: i32 = 488;
pub const R_ColConstraintElem_1: i32 = 489;
pub const R_ColConstraintElem_2: i32 = 490;
pub const R_ColConstraintElem_3: i32 = 491;
pub const R_ColConstraintElem_4: i32 = 492;
pub const R_ColConstraintElem_5: i32 = 493;
pub const R_ColConstraintElem_6: i32 = 494;
pub const R_ColConstraintElem_7: i32 = 495;
pub const R_ColConstraintElem_8: i32 = 496;
pub const R_ColConstraintElem_9: i32 = 497;
pub const R_opt_unique_null_treatment_1: i32 = 498;
pub const R_opt_unique_null_treatment_2: i32 = 499;
pub const R_opt_unique_null_treatment_3: i32 = 500;
pub const R_generated_when_1: i32 = 501;
pub const R_generated_when_2: i32 = 502;
pub const R_ConstraintAttr_1: i32 = 503;
pub const R_ConstraintAttr_2: i32 = 504;
pub const R_ConstraintAttr_3: i32 = 505;
pub const R_ConstraintAttr_4: i32 = 506;
pub const R_TableLikeClause_1: i32 = 507;
pub const R_TableLikeOptionList_1: i32 = 508;
pub const R_TableLikeOptionList_2: i32 = 509;
pub const R_TableLikeOptionList_3: i32 = 510;
pub const R_TableLikeOption_1: i32 = 511;
pub const R_TableLikeOption_2: i32 = 512;
pub const R_TableLikeOption_3: i32 = 513;
pub const R_TableLikeOption_4: i32 = 514;
pub const R_TableLikeOption_5: i32 = 515;
pub const R_TableLikeOption_6: i32 = 516;
pub const R_TableLikeOption_7: i32 = 517;
pub const R_TableLikeOption_8: i32 = 518;
pub const R_TableLikeOption_9: i32 = 519;
pub const R_TableLikeOption_10: i32 = 520;
pub const R_TableConstraint_1: i32 = 521;
pub const R_TableConstraint_2: i32 = 522;
pub const R_ConstraintElem_1: i32 = 523;
pub const R_ConstraintElem_2: i32 = 524;
pub const R_ConstraintElem_3: i32 = 525;
pub const R_ConstraintElem_4: i32 = 526;
pub const R_ConstraintElem_5: i32 = 527;
pub const R_ConstraintElem_6: i32 = 528;
pub const R_ConstraintElem_7: i32 = 529;
pub const R_opt_no_inherit_1: i32 = 530;
pub const R_opt_no_inherit_2: i32 = 531;
pub const R_opt_column_list_1: i32 = 532;
pub const R_opt_column_list_2: i32 = 533;
pub const R_columnList_1: i32 = 534;
pub const R_columnList_2: i32 = 535;
pub const R_columnElem_1: i32 = 536;
pub const R_opt_c_include_1: i32 = 537;
pub const R_opt_c_include_2: i32 = 538;
pub const R_key_match_1: i32 = 539;
pub const R_key_match_2: i32 = 540;
pub const R_key_match_3: i32 = 541;
pub const R_key_match_4: i32 = 542;
pub const R_ExclusionConstraintList_1: i32 = 543;
pub const R_ExclusionConstraintList_2: i32 = 544;
pub const R_ExclusionConstraintElem_1: i32 = 545;
pub const R_ExclusionConstraintElem_2: i32 = 546;
pub const R_OptWhereClause_1: i32 = 547;
pub const R_OptWhereClause_2: i32 = 548;
pub const R_key_actions_1: i32 = 549;
pub const R_key_actions_2: i32 = 550;
pub const R_key_actions_3: i32 = 551;
pub const R_key_actions_4: i32 = 552;
pub const R_key_actions_5: i32 = 553;
pub const R_key_update_1: i32 = 554;
pub const R_key_delete_1: i32 = 555;
pub const R_key_action_1: i32 = 556;
pub const R_key_action_2: i32 = 557;
pub const R_key_action_3: i32 = 558;
pub const R_key_action_4: i32 = 559;
pub const R_key_action_5: i32 = 560;
pub const R_OptInherit_1: i32 = 561;
pub const R_OptInherit_2: i32 = 562;
pub const R_OptPartitionSpec_1: i32 = 563;
pub const R_OptPartitionSpec_2: i32 = 564;
pub const R_PartitionSpec_1: i32 = 565;
pub const R_part_params_1: i32 = 566;
pub const R_part_params_2: i32 = 567;
pub const R_part_elem_1: i32 = 568;
pub const R_part_elem_2: i32 = 569;
pub const R_part_elem_3: i32 = 570;
pub const R_table_access_method_clause_1: i32 = 571;
pub const R_table_access_method_clause_2: i32 = 572;
pub const R_OptWith_1: i32 = 573;
pub const R_OptWith_2: i32 = 574;
pub const R_OptWith_3: i32 = 575;
pub const R_OnCommitOption_1: i32 = 576;
pub const R_OnCommitOption_2: i32 = 577;
pub const R_OnCommitOption_3: i32 = 578;
pub const R_OnCommitOption_4: i32 = 579;
pub const R_OptTableSpace_1: i32 = 580;
pub const R_OptTableSpace_2: i32 = 581;
pub const R_OptConsTableSpace_1: i32 = 582;
pub const R_OptConsTableSpace_2: i32 = 583;
pub const R_ExistingIndex_1: i32 = 584;
pub const R_CreateStatsStmt_1: i32 = 585;
pub const R_CreateStatsStmt_2: i32 = 586;
pub const R_stats_params_1: i32 = 587;
pub const R_stats_params_2: i32 = 588;
pub const R_stats_param_1: i32 = 589;
pub const R_stats_param_2: i32 = 590;
pub const R_stats_param_3: i32 = 591;
pub const R_AlterStatsStmt_1: i32 = 592;
pub const R_AlterStatsStmt_2: i32 = 593;
pub const R_CreateAsStmt_1: i32 = 594;
pub const R_CreateAsStmt_2: i32 = 595;
pub const R_create_as_target_1: i32 = 596;
pub const R_opt_with_data_1: i32 = 597;
pub const R_opt_with_data_2: i32 = 598;
pub const R_opt_with_data_3: i32 = 599;
pub const R_CreateMatViewStmt_1: i32 = 600;
pub const R_CreateMatViewStmt_2: i32 = 601;
pub const R_create_mv_target_1: i32 = 602;
pub const R_OptNoLog_1: i32 = 603;
pub const R_OptNoLog_2: i32 = 604;
pub const R_RefreshMatViewStmt_1: i32 = 605;
pub const R_CreateSeqStmt_1: i32 = 606;
pub const R_CreateSeqStmt_2: i32 = 607;
pub const R_AlterSeqStmt_1: i32 = 608;
pub const R_AlterSeqStmt_2: i32 = 609;
pub const R_OptSeqOptList_1: i32 = 610;
pub const R_OptSeqOptList_2: i32 = 611;
pub const R_OptParenthesizedSeqOptList_1: i32 = 612;
pub const R_OptParenthesizedSeqOptList_2: i32 = 613;
pub const R_SeqOptList_1: i32 = 614;
pub const R_SeqOptList_2: i32 = 615;
pub const R_SeqOptElem_1: i32 = 616;
pub const R_SeqOptElem_2: i32 = 617;
pub const R_SeqOptElem_3: i32 = 618;
pub const R_SeqOptElem_4: i32 = 619;
pub const R_SeqOptElem_5: i32 = 620;
pub const R_SeqOptElem_6: i32 = 621;
pub const R_SeqOptElem_7: i32 = 622;
pub const R_SeqOptElem_8: i32 = 623;
pub const R_SeqOptElem_9: i32 = 624;
pub const R_SeqOptElem_10: i32 = 625;
pub const R_SeqOptElem_11: i32 = 626;
pub const R_SeqOptElem_12: i32 = 627;
pub const R_SeqOptElem_13: i32 = 628;
pub const R_SeqOptElem_14: i32 = 629;
pub const R_SeqOptElem_15: i32 = 630;
pub const R_SeqOptElem_16: i32 = 631;
pub const R_opt_by_1: i32 = 632;
pub const R_opt_by_2: i32 = 633;
pub const R_NumericOnly_1: i32 = 634;
pub const R_NumericOnly_2: i32 = 635;
pub const R_NumericOnly_3: i32 = 636;
pub const R_NumericOnly_4: i32 = 637;
pub const R_NumericOnly_list_1: i32 = 638;
pub const R_NumericOnly_list_2: i32 = 639;
pub const R_CreatePLangStmt_1: i32 = 640;
pub const R_CreatePLangStmt_2: i32 = 641;
pub const R_opt_trusted_1: i32 = 642;
pub const R_opt_trusted_2: i32 = 643;
pub const R_handler_name_1: i32 = 644;
pub const R_handler_name_2: i32 = 645;
pub const R_opt_inline_handler_1: i32 = 646;
pub const R_opt_inline_handler_2: i32 = 647;
pub const R_validator_clause_1: i32 = 648;
pub const R_validator_clause_2: i32 = 649;
pub const R_opt_validator_1: i32 = 650;
pub const R_opt_validator_2: i32 = 651;
pub const R_opt_procedural_1: i32 = 652;
pub const R_opt_procedural_2: i32 = 653;
pub const R_CreateTableSpaceStmt_1: i32 = 654;
pub const R_OptTableSpaceOwner_1: i32 = 655;
pub const R_OptTableSpaceOwner_2: i32 = 656;
pub const R_DropTableSpaceStmt_1: i32 = 657;
pub const R_DropTableSpaceStmt_2: i32 = 658;
pub const R_CreateExtensionStmt_1: i32 = 659;
pub const R_CreateExtensionStmt_2: i32 = 660;
pub const R_create_extension_opt_list_1: i32 = 661;
pub const R_create_extension_opt_list_2: i32 = 662;
pub const R_create_extension_opt_item_1: i32 = 663;
pub const R_create_extension_opt_item_2: i32 = 664;
pub const R_create_extension_opt_item_3: i32 = 665;
pub const R_create_extension_opt_item_4: i32 = 666;
pub const R_AlterExtensionStmt_1: i32 = 667;
pub const R_alter_extension_opt_list_1: i32 = 668;
pub const R_alter_extension_opt_list_2: i32 = 669;
pub const R_alter_extension_opt_item_1: i32 = 670;
pub const R_AlterExtensionContentsStmt_1: i32 = 671;
pub const R_AlterExtensionContentsStmt_2: i32 = 672;
pub const R_AlterExtensionContentsStmt_3: i32 = 673;
pub const R_AlterExtensionContentsStmt_4: i32 = 674;
pub const R_AlterExtensionContentsStmt_5: i32 = 675;
pub const R_AlterExtensionContentsStmt_6: i32 = 676;
pub const R_AlterExtensionContentsStmt_7: i32 = 677;
pub const R_AlterExtensionContentsStmt_8: i32 = 678;
pub const R_AlterExtensionContentsStmt_9: i32 = 679;
pub const R_AlterExtensionContentsStmt_10: i32 = 680;
pub const R_AlterExtensionContentsStmt_11: i32 = 681;
pub const R_AlterExtensionContentsStmt_12: i32 = 682;
pub const R_AlterExtensionContentsStmt_13: i32 = 683;
pub const R_CreateFdwStmt_1: i32 = 684;
pub const R_fdw_option_1: i32 = 685;
pub const R_fdw_option_2: i32 = 686;
pub const R_fdw_option_3: i32 = 687;
pub const R_fdw_option_4: i32 = 688;
pub const R_fdw_options_1: i32 = 689;
pub const R_fdw_options_2: i32 = 690;
pub const R_opt_fdw_options_1: i32 = 691;
pub const R_opt_fdw_options_2: i32 = 692;
pub const R_AlterFdwStmt_1: i32 = 693;
pub const R_AlterFdwStmt_2: i32 = 694;
pub const R_create_generic_options_1: i32 = 695;
pub const R_create_generic_options_2: i32 = 696;
pub const R_generic_option_list_1: i32 = 697;
pub const R_generic_option_list_2: i32 = 698;
pub const R_alter_generic_options_1: i32 = 699;
pub const R_alter_generic_option_list_1: i32 = 700;
pub const R_alter_generic_option_list_2: i32 = 701;
pub const R_alter_generic_option_elem_1: i32 = 702;
pub const R_alter_generic_option_elem_2: i32 = 703;
pub const R_alter_generic_option_elem_3: i32 = 704;
pub const R_alter_generic_option_elem_4: i32 = 705;
pub const R_generic_option_elem_1: i32 = 706;
pub const R_generic_option_name_1: i32 = 707;
pub const R_generic_option_arg_1: i32 = 708;
pub const R_CreateForeignServerStmt_1: i32 = 709;
pub const R_CreateForeignServerStmt_2: i32 = 710;
pub const R_opt_type_1: i32 = 711;
pub const R_opt_type_2: i32 = 712;
pub const R_foreign_server_version_1: i32 = 713;
pub const R_foreign_server_version_2: i32 = 714;
pub const R_opt_foreign_server_version_1: i32 = 715;
pub const R_opt_foreign_server_version_2: i32 = 716;
pub const R_AlterForeignServerStmt_1: i32 = 717;
pub const R_AlterForeignServerStmt_2: i32 = 718;
pub const R_AlterForeignServerStmt_3: i32 = 719;
pub const R_CreateForeignTableStmt_1: i32 = 720;
pub const R_CreateForeignTableStmt_2: i32 = 721;
pub const R_CreateForeignTableStmt_3: i32 = 722;
pub const R_CreateForeignTableStmt_4: i32 = 723;
pub const R_ImportForeignSchemaStmt_1: i32 = 724;
pub const R_import_qualification_type_1: i32 = 725;
pub const R_import_qualification_type_2: i32 = 726;
pub const R_import_qualification_1: i32 = 727;
pub const R_import_qualification_2: i32 = 728;
pub const R_CreateUserMappingStmt_1: i32 = 729;
pub const R_CreateUserMappingStmt_2: i32 = 730;
pub const R_auth_ident_1: i32 = 731;
pub const R_auth_ident_2: i32 = 732;
pub const R_DropUserMappingStmt_1: i32 = 733;
pub const R_DropUserMappingStmt_2: i32 = 734;
pub const R_AlterUserMappingStmt_1: i32 = 735;
pub const R_CreatePolicyStmt_1: i32 = 736;
pub const R_AlterPolicyStmt_1: i32 = 737;
pub const R_RowSecurityOptionalExpr_1: i32 = 738;
pub const R_RowSecurityOptionalExpr_2: i32 = 739;
pub const R_RowSecurityOptionalWithCheck_1: i32 = 740;
pub const R_RowSecurityOptionalWithCheck_2: i32 = 741;
pub const R_RowSecurityDefaultToRole_1: i32 = 742;
pub const R_RowSecurityDefaultToRole_2: i32 = 743;
pub const R_RowSecurityOptionalToRole_1: i32 = 744;
pub const R_RowSecurityOptionalToRole_2: i32 = 745;
pub const R_RowSecurityDefaultPermissive_1: i32 = 746;
pub const R_RowSecurityDefaultPermissive_2: i32 = 747;
pub const R_RowSecurityDefaultForCmd_1: i32 = 748;
pub const R_RowSecurityDefaultForCmd_2: i32 = 749;
pub const R_row_security_cmd_1: i32 = 750;
pub const R_row_security_cmd_2: i32 = 751;
pub const R_row_security_cmd_3: i32 = 752;
pub const R_row_security_cmd_4: i32 = 753;
pub const R_row_security_cmd_5: i32 = 754;
pub const R_CreateAmStmt_1: i32 = 755;
pub const R_am_type_1: i32 = 756;
pub const R_am_type_2: i32 = 757;
pub const R_CreateTrigStmt_1: i32 = 758;
pub const R_CreateTrigStmt_2: i32 = 759;
pub const R_TriggerActionTime_1: i32 = 760;
pub const R_TriggerActionTime_2: i32 = 761;
pub const R_TriggerActionTime_3: i32 = 762;
pub const R_TriggerEvents_1: i32 = 763;
pub const R_TriggerEvents_2: i32 = 764;
pub const R_TriggerOneEvent_1: i32 = 765;
pub const R_TriggerOneEvent_2: i32 = 766;
pub const R_TriggerOneEvent_3: i32 = 767;
pub const R_TriggerOneEvent_4: i32 = 768;
pub const R_TriggerOneEvent_5: i32 = 769;
pub const R_TriggerReferencing_1: i32 = 770;
pub const R_TriggerReferencing_2: i32 = 771;
pub const R_TriggerTransitions_1: i32 = 772;
pub const R_TriggerTransitions_2: i32 = 773;
pub const R_TriggerTransition_1: i32 = 774;
pub const R_TransitionOldOrNew_1: i32 = 775;
pub const R_TransitionOldOrNew_2: i32 = 776;
pub const R_TransitionRowOrTable_1: i32 = 777;
pub const R_TransitionRowOrTable_2: i32 = 778;
pub const R_TransitionRelName_1: i32 = 779;
pub const R_TriggerForSpec_1: i32 = 780;
pub const R_TriggerForSpec_2: i32 = 781;
pub const R_TriggerForOptEach_1: i32 = 782;
pub const R_TriggerForOptEach_2: i32 = 783;
pub const R_TriggerForType_1: i32 = 784;
pub const R_TriggerForType_2: i32 = 785;
pub const R_TriggerWhen_1: i32 = 786;
pub const R_TriggerWhen_2: i32 = 787;
pub const R_FUNCTION_or_PROCEDURE_1: i32 = 788;
pub const R_FUNCTION_or_PROCEDURE_2: i32 = 789;
pub const R_TriggerFuncArgs_1: i32 = 790;
pub const R_TriggerFuncArgs_2: i32 = 791;
pub const R_TriggerFuncArgs_3: i32 = 792;
pub const R_TriggerFuncArg_1: i32 = 793;
pub const R_TriggerFuncArg_2: i32 = 794;
pub const R_TriggerFuncArg_3: i32 = 795;
pub const R_TriggerFuncArg_4: i32 = 796;
pub const R_OptConstrFromTable_1: i32 = 797;
pub const R_OptConstrFromTable_2: i32 = 798;
pub const R_ConstraintAttributeSpec_1: i32 = 799;
pub const R_ConstraintAttributeSpec_2: i32 = 800;
pub const R_ConstraintAttributeElem_1: i32 = 801;
pub const R_ConstraintAttributeElem_2: i32 = 802;
pub const R_ConstraintAttributeElem_3: i32 = 803;
pub const R_ConstraintAttributeElem_4: i32 = 804;
pub const R_ConstraintAttributeElem_5: i32 = 805;
pub const R_ConstraintAttributeElem_6: i32 = 806;
pub const R_CreateEventTrigStmt_1: i32 = 807;
pub const R_CreateEventTrigStmt_2: i32 = 808;
pub const R_event_trigger_when_list_1: i32 = 809;
pub const R_event_trigger_when_list_2: i32 = 810;
pub const R_event_trigger_when_item_1: i32 = 811;
pub const R_event_trigger_value_list_1: i32 = 812;
pub const R_event_trigger_value_list_2: i32 = 813;
pub const R_AlterEventTrigStmt_1: i32 = 814;
pub const R_enable_trigger_1: i32 = 815;
pub const R_enable_trigger_2: i32 = 816;
pub const R_enable_trigger_3: i32 = 817;
pub const R_enable_trigger_4: i32 = 818;
pub const R_CreateAssertionStmt_1: i32 = 819;
pub const R_DefineStmt_1: i32 = 820;
pub const R_DefineStmt_2: i32 = 821;
pub const R_DefineStmt_3: i32 = 822;
pub const R_DefineStmt_4: i32 = 823;
pub const R_DefineStmt_5: i32 = 824;
pub const R_DefineStmt_6: i32 = 825;
pub const R_DefineStmt_7: i32 = 826;
pub const R_DefineStmt_8: i32 = 827;
pub const R_DefineStmt_9: i32 = 828;
pub const R_DefineStmt_10: i32 = 829;
pub const R_DefineStmt_11: i32 = 830;
pub const R_DefineStmt_12: i32 = 831;
pub const R_DefineStmt_13: i32 = 832;
pub const R_DefineStmt_14: i32 = 833;
pub const R_DefineStmt_15: i32 = 834;
pub const R_DefineStmt_16: i32 = 835;
pub const R_definition_1: i32 = 836;
pub const R_def_list_1: i32 = 837;
pub const R_def_list_2: i32 = 838;
pub const R_def_elem_1: i32 = 839;
pub const R_def_elem_2: i32 = 840;
pub const R_def_arg_1: i32 = 841;
pub const R_def_arg_2: i32 = 842;
pub const R_def_arg_3: i32 = 843;
pub const R_def_arg_4: i32 = 844;
pub const R_def_arg_5: i32 = 845;
pub const R_def_arg_6: i32 = 846;
pub const R_old_aggr_definition_1: i32 = 847;
pub const R_old_aggr_list_1: i32 = 848;
pub const R_old_aggr_list_2: i32 = 849;
pub const R_old_aggr_elem_1: i32 = 850;
pub const R_opt_enum_val_list_1: i32 = 851;
pub const R_opt_enum_val_list_2: i32 = 852;
pub const R_enum_val_list_1: i32 = 853;
pub const R_enum_val_list_2: i32 = 854;
pub const R_AlterEnumStmt_1: i32 = 855;
pub const R_AlterEnumStmt_2: i32 = 856;
pub const R_AlterEnumStmt_3: i32 = 857;
pub const R_AlterEnumStmt_4: i32 = 858;
pub const R_opt_if_not_exists_1: i32 = 859;
pub const R_opt_if_not_exists_2: i32 = 860;
pub const R_CreateOpClassStmt_1: i32 = 861;
pub const R_opclass_item_list_1: i32 = 862;
pub const R_opclass_item_list_2: i32 = 863;
pub const R_opclass_item_1: i32 = 864;
pub const R_opclass_item_2: i32 = 865;
pub const R_opclass_item_3: i32 = 866;
pub const R_opclass_item_4: i32 = 867;
pub const R_opclass_item_5: i32 = 868;
pub const R_opt_default_1: i32 = 869;
pub const R_opt_default_2: i32 = 870;
pub const R_opt_opfamily_1: i32 = 871;
pub const R_opt_opfamily_2: i32 = 872;
pub const R_opclass_purpose_1: i32 = 873;
pub const R_opclass_purpose_2: i32 = 874;
pub const R_opclass_purpose_3: i32 = 875;
pub const R_opt_recheck_1: i32 = 876;
pub const R_opt_recheck_2: i32 = 877;
pub const R_CreateOpFamilyStmt_1: i32 = 878;
pub const R_AlterOpFamilyStmt_1: i32 = 879;
pub const R_AlterOpFamilyStmt_2: i32 = 880;
pub const R_opclass_drop_list_1: i32 = 881;
pub const R_opclass_drop_list_2: i32 = 882;
pub const R_opclass_drop_1: i32 = 883;
pub const R_opclass_drop_2: i32 = 884;
pub const R_DropOpClassStmt_1: i32 = 885;
pub const R_DropOpClassStmt_2: i32 = 886;
pub const R_DropOpFamilyStmt_1: i32 = 887;
pub const R_DropOpFamilyStmt_2: i32 = 888;
pub const R_DropOwnedStmt_1: i32 = 889;
pub const R_ReassignOwnedStmt_1: i32 = 890;
pub const R_DropStmt_1: i32 = 891;
pub const R_DropStmt_2: i32 = 892;
pub const R_DropStmt_3: i32 = 893;
pub const R_DropStmt_4: i32 = 894;
pub const R_DropStmt_5: i32 = 895;
pub const R_DropStmt_6: i32 = 896;
pub const R_DropStmt_7: i32 = 897;
pub const R_DropStmt_8: i32 = 898;
pub const R_DropStmt_9: i32 = 899;
pub const R_DropStmt_10: i32 = 900;
pub const R_DropStmt_11: i32 = 901;
pub const R_DropStmt_12: i32 = 902;
pub const R_object_type_any_name_1: i32 = 903;
pub const R_object_type_any_name_2: i32 = 904;
pub const R_object_type_any_name_3: i32 = 905;
pub const R_object_type_any_name_4: i32 = 906;
pub const R_object_type_any_name_5: i32 = 907;
pub const R_object_type_any_name_6: i32 = 908;
pub const R_object_type_any_name_7: i32 = 909;
pub const R_object_type_any_name_8: i32 = 910;
pub const R_object_type_any_name_9: i32 = 911;
pub const R_object_type_any_name_10: i32 = 912;
pub const R_object_type_any_name_11: i32 = 913;
pub const R_object_type_any_name_12: i32 = 914;
pub const R_object_type_any_name_13: i32 = 915;
pub const R_object_type_name_1: i32 = 916;
pub const R_object_type_name_2: i32 = 917;
pub const R_object_type_name_3: i32 = 918;
pub const R_object_type_name_4: i32 = 919;
pub const R_object_type_name_5: i32 = 920;
pub const R_drop_type_name_1: i32 = 921;
pub const R_drop_type_name_2: i32 = 922;
pub const R_drop_type_name_3: i32 = 923;
pub const R_drop_type_name_4: i32 = 924;
pub const R_drop_type_name_5: i32 = 925;
pub const R_drop_type_name_6: i32 = 926;
pub const R_drop_type_name_7: i32 = 927;
pub const R_drop_type_name_8: i32 = 928;
pub const R_object_type_name_on_any_name_1: i32 = 929;
pub const R_object_type_name_on_any_name_2: i32 = 930;
pub const R_object_type_name_on_any_name_3: i32 = 931;
pub const R_any_name_list_1: i32 = 932;
pub const R_any_name_list_2: i32 = 933;
pub const R_any_name_1: i32 = 934;
pub const R_any_name_2: i32 = 935;
pub const R_attrs_1: i32 = 936;
pub const R_attrs_2: i32 = 937;
pub const R_type_name_list_1: i32 = 938;
pub const R_type_name_list_2: i32 = 939;
pub const R_TruncateStmt_1: i32 = 940;
pub const R_opt_restart_seqs_1: i32 = 941;
pub const R_opt_restart_seqs_2: i32 = 942;
pub const R_opt_restart_seqs_3: i32 = 943;
pub const R_CommentStmt_1: i32 = 944;
pub const R_CommentStmt_2: i32 = 945;
pub const R_CommentStmt_3: i32 = 946;
pub const R_CommentStmt_4: i32 = 947;
pub const R_CommentStmt_5: i32 = 948;
pub const R_CommentStmt_6: i32 = 949;
pub const R_CommentStmt_7: i32 = 950;
pub const R_CommentStmt_8: i32 = 951;
pub const R_CommentStmt_9: i32 = 952;
pub const R_CommentStmt_10: i32 = 953;
pub const R_CommentStmt_11: i32 = 954;
pub const R_CommentStmt_12: i32 = 955;
pub const R_CommentStmt_13: i32 = 956;
pub const R_CommentStmt_14: i32 = 957;
pub const R_CommentStmt_15: i32 = 958;
pub const R_CommentStmt_16: i32 = 959;
pub const R_CommentStmt_17: i32 = 960;
pub const R_CommentStmt_18: i32 = 961;
pub const R_comment_text_1: i32 = 962;
pub const R_comment_text_2: i32 = 963;
pub const R_SecLabelStmt_1: i32 = 964;
pub const R_SecLabelStmt_2: i32 = 965;
pub const R_SecLabelStmt_3: i32 = 966;
pub const R_SecLabelStmt_4: i32 = 967;
pub const R_SecLabelStmt_5: i32 = 968;
pub const R_SecLabelStmt_6: i32 = 969;
pub const R_SecLabelStmt_7: i32 = 970;
pub const R_SecLabelStmt_8: i32 = 971;
pub const R_SecLabelStmt_9: i32 = 972;
pub const R_SecLabelStmt_10: i32 = 973;
pub const R_opt_provider_1: i32 = 974;
pub const R_opt_provider_2: i32 = 975;
pub const R_security_label_1: i32 = 976;
pub const R_security_label_2: i32 = 977;
pub const R_FetchStmt_1: i32 = 978;
pub const R_FetchStmt_2: i32 = 979;
pub const R_fetch_args_1: i32 = 980;
pub const R_fetch_args_2: i32 = 981;
pub const R_fetch_args_3: i32 = 982;
pub const R_fetch_args_4: i32 = 983;
pub const R_fetch_args_5: i32 = 984;
pub const R_fetch_args_6: i32 = 985;
pub const R_fetch_args_7: i32 = 986;
pub const R_fetch_args_8: i32 = 987;
pub const R_fetch_args_9: i32 = 988;
pub const R_fetch_args_10: i32 = 989;
pub const R_fetch_args_11: i32 = 990;
pub const R_fetch_args_12: i32 = 991;
pub const R_fetch_args_13: i32 = 992;
pub const R_fetch_args_14: i32 = 993;
pub const R_fetch_args_15: i32 = 994;
pub const R_fetch_args_16: i32 = 995;
pub const R_from_in_1: i32 = 996;
pub const R_from_in_2: i32 = 997;
pub const R_opt_from_in_1: i32 = 998;
pub const R_opt_from_in_2: i32 = 999;
pub const R_GrantStmt_1: i32 = 1000;
pub const R_RevokeStmt_1: i32 = 1001;
pub const R_RevokeStmt_2: i32 = 1002;
pub const R_privileges_1: i32 = 1003;
pub const R_privileges_2: i32 = 1004;
pub const R_privileges_3: i32 = 1005;
pub const R_privileges_4: i32 = 1006;
pub const R_privileges_5: i32 = 1007;
pub const R_privilege_list_1: i32 = 1008;
pub const R_privilege_list_2: i32 = 1009;
pub const R_privilege_1: i32 = 1010;
pub const R_privilege_2: i32 = 1011;
pub const R_privilege_3: i32 = 1012;
pub const R_privilege_4: i32 = 1013;
pub const R_privilege_5: i32 = 1014;
pub const R_parameter_name_list_1: i32 = 1015;
pub const R_parameter_name_list_2: i32 = 1016;
pub const R_parameter_name_1: i32 = 1017;
pub const R_parameter_name_2: i32 = 1018;
pub const R_privilege_target_1: i32 = 1019;
pub const R_privilege_target_2: i32 = 1020;
pub const R_privilege_target_3: i32 = 1021;
pub const R_privilege_target_4: i32 = 1022;
pub const R_privilege_target_5: i32 = 1023;
pub const R_privilege_target_6: i32 = 1024;
pub const R_privilege_target_7: i32 = 1025;
pub const R_privilege_target_8: i32 = 1026;
pub const R_privilege_target_9: i32 = 1027;
pub const R_privilege_target_10: i32 = 1028;
pub const R_privilege_target_11: i32 = 1029;
pub const R_privilege_target_12: i32 = 1030;
pub const R_privilege_target_13: i32 = 1031;
pub const R_privilege_target_14: i32 = 1032;
pub const R_privilege_target_15: i32 = 1033;
pub const R_privilege_target_16: i32 = 1034;
pub const R_privilege_target_17: i32 = 1035;
pub const R_privilege_target_18: i32 = 1036;
pub const R_privilege_target_19: i32 = 1037;
pub const R_privilege_target_20: i32 = 1038;
pub const R_privilege_target_21: i32 = 1039;
pub const R_grantee_list_1: i32 = 1040;
pub const R_grantee_list_2: i32 = 1041;
pub const R_grantee_1: i32 = 1042;
pub const R_grantee_2: i32 = 1043;
pub const R_opt_grant_grant_option_1: i32 = 1044;
pub const R_opt_grant_grant_option_2: i32 = 1045;
pub const R_GrantRoleStmt_1: i32 = 1046;
pub const R_GrantRoleStmt_2: i32 = 1047;
pub const R_RevokeRoleStmt_1: i32 = 1048;
pub const R_RevokeRoleStmt_2: i32 = 1049;
pub const R_grant_role_opt_list_1: i32 = 1050;
pub const R_grant_role_opt_list_2: i32 = 1051;
pub const R_grant_role_opt_1: i32 = 1052;
pub const R_grant_role_opt_value_1: i32 = 1053;
pub const R_grant_role_opt_value_2: i32 = 1054;
pub const R_grant_role_opt_value_3: i32 = 1055;
pub const R_opt_granted_by_1: i32 = 1056;
pub const R_opt_granted_by_2: i32 = 1057;
pub const R_AlterDefaultPrivilegesStmt_1: i32 = 1058;
pub const R_DefACLOptionList_1: i32 = 1059;
pub const R_DefACLOptionList_2: i32 = 1060;
pub const R_DefACLOption_1: i32 = 1061;
pub const R_DefACLOption_2: i32 = 1062;
pub const R_DefACLOption_3: i32 = 1063;
pub const R_DefACLAction_1: i32 = 1064;
pub const R_DefACLAction_2: i32 = 1065;
pub const R_DefACLAction_3: i32 = 1066;
pub const R_defacl_privilege_target_1: i32 = 1067;
pub const R_defacl_privilege_target_2: i32 = 1068;
pub const R_defacl_privilege_target_3: i32 = 1069;
pub const R_defacl_privilege_target_4: i32 = 1070;
pub const R_defacl_privilege_target_5: i32 = 1071;
pub const R_defacl_privilege_target_6: i32 = 1072;
pub const R_IndexStmt_1: i32 = 1073;
pub const R_IndexStmt_2: i32 = 1074;
pub const R_opt_unique_1: i32 = 1075;
pub const R_opt_unique_2: i32 = 1076;
pub const R_access_method_clause_1: i32 = 1077;
pub const R_access_method_clause_2: i32 = 1078;
pub const R_index_params_1: i32 = 1079;
pub const R_index_params_2: i32 = 1080;
pub const R_index_elem_options_1: i32 = 1081;
pub const R_index_elem_options_2: i32 = 1082;
pub const R_index_elem_1: i32 = 1083;
pub const R_index_elem_2: i32 = 1084;
pub const R_index_elem_3: i32 = 1085;
pub const R_opt_include_1: i32 = 1086;
pub const R_opt_include_2: i32 = 1087;
pub const R_index_including_params_1: i32 = 1088;
pub const R_index_including_params_2: i32 = 1089;
pub const R_opt_collate_1: i32 = 1090;
pub const R_opt_collate_2: i32 = 1091;
pub const R_opt_asc_desc_1: i32 = 1092;
pub const R_opt_asc_desc_2: i32 = 1093;
pub const R_opt_asc_desc_3: i32 = 1094;
pub const R_opt_nulls_order_1: i32 = 1095;
pub const R_opt_nulls_order_2: i32 = 1096;
pub const R_opt_nulls_order_3: i32 = 1097;
pub const R_CreateFunctionStmt_1: i32 = 1098;
pub const R_CreateFunctionStmt_2: i32 = 1099;
pub const R_CreateFunctionStmt_3: i32 = 1100;
pub const R_CreateFunctionStmt_4: i32 = 1101;
pub const R_opt_or_replace_1: i32 = 1102;
pub const R_opt_or_replace_2: i32 = 1103;
pub const R_func_args_1: i32 = 1104;
pub const R_func_args_2: i32 = 1105;
pub const R_func_args_list_1: i32 = 1106;
pub const R_func_args_list_2: i32 = 1107;
pub const R_function_with_argtypes_list_1: i32 = 1108;
pub const R_function_with_argtypes_list_2: i32 = 1109;
pub const R_function_with_argtypes_1: i32 = 1110;
pub const R_function_with_argtypes_2: i32 = 1111;
pub const R_function_with_argtypes_3: i32 = 1112;
pub const R_function_with_argtypes_4: i32 = 1113;
pub const R_func_args_with_defaults_1: i32 = 1114;
pub const R_func_args_with_defaults_2: i32 = 1115;
pub const R_func_args_with_defaults_list_1: i32 = 1116;
pub const R_func_args_with_defaults_list_2: i32 = 1117;
pub const R_func_arg_1: i32 = 1118;
pub const R_func_arg_2: i32 = 1119;
pub const R_func_arg_3: i32 = 1120;
pub const R_func_arg_4: i32 = 1121;
pub const R_func_arg_5: i32 = 1122;
pub const R_arg_class_1: i32 = 1123;
pub const R_arg_class_2: i32 = 1124;
pub const R_arg_class_3: i32 = 1125;
pub const R_arg_class_4: i32 = 1126;
pub const R_arg_class_5: i32 = 1127;
pub const R_param_name_1: i32 = 1128;
pub const R_func_return_1: i32 = 1129;
pub const R_func_type_1: i32 = 1130;
pub const R_func_type_2: i32 = 1131;
pub const R_func_type_3: i32 = 1132;
pub const R_func_arg_with_default_1: i32 = 1133;
pub const R_func_arg_with_default_2: i32 = 1134;
pub const R_func_arg_with_default_3: i32 = 1135;
pub const R_aggr_arg_1: i32 = 1136;
pub const R_aggr_args_1: i32 = 1137;
pub const R_aggr_args_2: i32 = 1138;
pub const R_aggr_args_3: i32 = 1139;
pub const R_aggr_args_4: i32 = 1140;
pub const R_aggr_args_list_1: i32 = 1141;
pub const R_aggr_args_list_2: i32 = 1142;
pub const R_aggregate_with_argtypes_1: i32 = 1143;
pub const R_aggregate_with_argtypes_list_1: i32 = 1144;
pub const R_aggregate_with_argtypes_list_2: i32 = 1145;
pub const R_opt_createfunc_opt_list_1: i32 = 1146;
pub const R_opt_createfunc_opt_list_2: i32 = 1147;
pub const R_createfunc_opt_list_1: i32 = 1148;
pub const R_createfunc_opt_list_2: i32 = 1149;
pub const R_common_func_opt_item_1: i32 = 1150;
pub const R_common_func_opt_item_2: i32 = 1151;
pub const R_common_func_opt_item_3: i32 = 1152;
pub const R_common_func_opt_item_4: i32 = 1153;
pub const R_common_func_opt_item_5: i32 = 1154;
pub const R_common_func_opt_item_6: i32 = 1155;
pub const R_common_func_opt_item_7: i32 = 1156;
pub const R_common_func_opt_item_8: i32 = 1157;
pub const R_common_func_opt_item_9: i32 = 1158;
pub const R_common_func_opt_item_10: i32 = 1159;
pub const R_common_func_opt_item_11: i32 = 1160;
pub const R_common_func_opt_item_12: i32 = 1161;
pub const R_common_func_opt_item_13: i32 = 1162;
pub const R_common_func_opt_item_14: i32 = 1163;
pub const R_common_func_opt_item_15: i32 = 1164;
pub const R_common_func_opt_item_16: i32 = 1165;
pub const R_common_func_opt_item_17: i32 = 1166;
pub const R_createfunc_opt_item_1: i32 = 1167;
pub const R_createfunc_opt_item_2: i32 = 1168;
pub const R_createfunc_opt_item_3: i32 = 1169;
pub const R_createfunc_opt_item_4: i32 = 1170;
pub const R_createfunc_opt_item_5: i32 = 1171;
pub const R_func_as_1: i32 = 1172;
pub const R_func_as_2: i32 = 1173;
pub const R_ReturnStmt_1: i32 = 1174;
pub const R_opt_routine_body_1: i32 = 1175;
pub const R_opt_routine_body_2: i32 = 1176;
pub const R_opt_routine_body_3: i32 = 1177;
pub const R_routine_body_stmt_list_1: i32 = 1178;
pub const R_routine_body_stmt_list_2: i32 = 1179;
pub const R_routine_body_stmt_1: i32 = 1180;
pub const R_routine_body_stmt_2: i32 = 1181;
pub const R_transform_type_list_1: i32 = 1182;
pub const R_transform_type_list_2: i32 = 1183;
pub const R_opt_definition_1: i32 = 1184;
pub const R_opt_definition_2: i32 = 1185;
pub const R_table_func_column_1: i32 = 1186;
pub const R_table_func_column_list_1: i32 = 1187;
pub const R_table_func_column_list_2: i32 = 1188;
pub const R_AlterFunctionStmt_1: i32 = 1189;
pub const R_AlterFunctionStmt_2: i32 = 1190;
pub const R_AlterFunctionStmt_3: i32 = 1191;
pub const R_alterfunc_opt_list_1: i32 = 1192;
pub const R_alterfunc_opt_list_2: i32 = 1193;
pub const R_opt_restrict_1: i32 = 1194;
pub const R_opt_restrict_2: i32 = 1195;
pub const R_RemoveFuncStmt_1: i32 = 1196;
pub const R_RemoveFuncStmt_2: i32 = 1197;
pub const R_RemoveFuncStmt_3: i32 = 1198;
pub const R_RemoveFuncStmt_4: i32 = 1199;
pub const R_RemoveFuncStmt_5: i32 = 1200;
pub const R_RemoveFuncStmt_6: i32 = 1201;
pub const R_RemoveAggrStmt_1: i32 = 1202;
pub const R_RemoveAggrStmt_2: i32 = 1203;
pub const R_RemoveOperStmt_1: i32 = 1204;
pub const R_RemoveOperStmt_2: i32 = 1205;
pub const R_oper_argtypes_1: i32 = 1206;
pub const R_oper_argtypes_2: i32 = 1207;
pub const R_oper_argtypes_3: i32 = 1208;
pub const R_oper_argtypes_4: i32 = 1209;
pub const R_any_operator_1: i32 = 1210;
pub const R_any_operator_2: i32 = 1211;
pub const R_operator_with_argtypes_list_1: i32 = 1212;
pub const R_operator_with_argtypes_list_2: i32 = 1213;
pub const R_operator_with_argtypes_1: i32 = 1214;
pub const R_DoStmt_1: i32 = 1215;
pub const R_dostmt_opt_list_1: i32 = 1216;
pub const R_dostmt_opt_list_2: i32 = 1217;
pub const R_dostmt_opt_item_1: i32 = 1218;
pub const R_dostmt_opt_item_2: i32 = 1219;
pub const R_CreateCastStmt_1: i32 = 1220;
pub const R_CreateCastStmt_2: i32 = 1221;
pub const R_CreateCastStmt_3: i32 = 1222;
pub const R_cast_context_1: i32 = 1223;
pub const R_cast_context_2: i32 = 1224;
pub const R_cast_context_3: i32 = 1225;
pub const R_DropCastStmt_1: i32 = 1226;
pub const R_opt_if_exists_1: i32 = 1227;
pub const R_opt_if_exists_2: i32 = 1228;
pub const R_CreateTransformStmt_1: i32 = 1229;
pub const R_transform_element_list_1: i32 = 1230;
pub const R_transform_element_list_2: i32 = 1231;
pub const R_transform_element_list_3: i32 = 1232;
pub const R_transform_element_list_4: i32 = 1233;
pub const R_DropTransformStmt_1: i32 = 1234;
pub const R_ReindexStmt_1: i32 = 1235;
pub const R_ReindexStmt_2: i32 = 1236;
pub const R_ReindexStmt_3: i32 = 1237;
pub const R_reindex_target_relation_1: i32 = 1238;
pub const R_reindex_target_relation_2: i32 = 1239;
pub const R_reindex_target_all_1: i32 = 1240;
pub const R_reindex_target_all_2: i32 = 1241;
pub const R_opt_reindex_option_list_1: i32 = 1242;
pub const R_opt_reindex_option_list_2: i32 = 1243;
pub const R_AlterTblSpcStmt_1: i32 = 1244;
pub const R_AlterTblSpcStmt_2: i32 = 1245;
pub const R_RenameStmt_1: i32 = 1246;
pub const R_RenameStmt_2: i32 = 1247;
pub const R_RenameStmt_3: i32 = 1248;
pub const R_RenameStmt_4: i32 = 1249;
pub const R_RenameStmt_5: i32 = 1250;
pub const R_RenameStmt_6: i32 = 1251;
pub const R_RenameStmt_7: i32 = 1252;
pub const R_RenameStmt_8: i32 = 1253;
pub const R_RenameStmt_9: i32 = 1254;
pub const R_RenameStmt_10: i32 = 1255;
pub const R_RenameStmt_11: i32 = 1256;
pub const R_RenameStmt_12: i32 = 1257;
pub const R_RenameStmt_13: i32 = 1258;
pub const R_RenameStmt_14: i32 = 1259;
pub const R_RenameStmt_15: i32 = 1260;
pub const R_RenameStmt_16: i32 = 1261;
pub const R_RenameStmt_17: i32 = 1262;
pub const R_RenameStmt_18: i32 = 1263;
pub const R_RenameStmt_19: i32 = 1264;
pub const R_RenameStmt_20: i32 = 1265;
pub const R_RenameStmt_21: i32 = 1266;
pub const R_RenameStmt_22: i32 = 1267;
pub const R_RenameStmt_23: i32 = 1268;
pub const R_RenameStmt_24: i32 = 1269;
pub const R_RenameStmt_25: i32 = 1270;
pub const R_RenameStmt_26: i32 = 1271;
pub const R_RenameStmt_27: i32 = 1272;
pub const R_RenameStmt_28: i32 = 1273;
pub const R_RenameStmt_29: i32 = 1274;
pub const R_RenameStmt_30: i32 = 1275;
pub const R_RenameStmt_31: i32 = 1276;
pub const R_RenameStmt_32: i32 = 1277;
pub const R_RenameStmt_33: i32 = 1278;
pub const R_RenameStmt_34: i32 = 1279;
pub const R_RenameStmt_35: i32 = 1280;
pub const R_RenameStmt_36: i32 = 1281;
pub const R_RenameStmt_37: i32 = 1282;
pub const R_RenameStmt_38: i32 = 1283;
pub const R_RenameStmt_39: i32 = 1284;
pub const R_RenameStmt_40: i32 = 1285;
pub const R_RenameStmt_41: i32 = 1286;
pub const R_RenameStmt_42: i32 = 1287;
pub const R_RenameStmt_43: i32 = 1288;
pub const R_RenameStmt_44: i32 = 1289;
pub const R_RenameStmt_45: i32 = 1290;
pub const R_RenameStmt_46: i32 = 1291;
pub const R_RenameStmt_47: i32 = 1292;
pub const R_RenameStmt_48: i32 = 1293;
pub const R_RenameStmt_49: i32 = 1294;
pub const R_RenameStmt_50: i32 = 1295;
pub const R_RenameStmt_51: i32 = 1296;
pub const R_RenameStmt_52: i32 = 1297;
pub const R_RenameStmt_53: i32 = 1298;
pub const R_RenameStmt_54: i32 = 1299;
pub const R_RenameStmt_55: i32 = 1300;
pub const R_opt_column_1: i32 = 1301;
pub const R_opt_column_2: i32 = 1302;
pub const R_opt_set_data_1: i32 = 1303;
pub const R_opt_set_data_2: i32 = 1304;
pub const R_AlterObjectDependsStmt_1: i32 = 1305;
pub const R_AlterObjectDependsStmt_2: i32 = 1306;
pub const R_AlterObjectDependsStmt_3: i32 = 1307;
pub const R_AlterObjectDependsStmt_4: i32 = 1308;
pub const R_AlterObjectDependsStmt_5: i32 = 1309;
pub const R_AlterObjectDependsStmt_6: i32 = 1310;
pub const R_opt_no_1: i32 = 1311;
pub const R_opt_no_2: i32 = 1312;
pub const R_AlterObjectSchemaStmt_1: i32 = 1313;
pub const R_AlterObjectSchemaStmt_2: i32 = 1314;
pub const R_AlterObjectSchemaStmt_3: i32 = 1315;
pub const R_AlterObjectSchemaStmt_4: i32 = 1316;
pub const R_AlterObjectSchemaStmt_5: i32 = 1317;
pub const R_AlterObjectSchemaStmt_6: i32 = 1318;
pub const R_AlterObjectSchemaStmt_7: i32 = 1319;
pub const R_AlterObjectSchemaStmt_8: i32 = 1320;
pub const R_AlterObjectSchemaStmt_9: i32 = 1321;
pub const R_AlterObjectSchemaStmt_10: i32 = 1322;
pub const R_AlterObjectSchemaStmt_11: i32 = 1323;
pub const R_AlterObjectSchemaStmt_12: i32 = 1324;
pub const R_AlterObjectSchemaStmt_13: i32 = 1325;
pub const R_AlterObjectSchemaStmt_14: i32 = 1326;
pub const R_AlterObjectSchemaStmt_15: i32 = 1327;
pub const R_AlterObjectSchemaStmt_16: i32 = 1328;
pub const R_AlterObjectSchemaStmt_17: i32 = 1329;
pub const R_AlterObjectSchemaStmt_18: i32 = 1330;
pub const R_AlterObjectSchemaStmt_19: i32 = 1331;
pub const R_AlterObjectSchemaStmt_20: i32 = 1332;
pub const R_AlterObjectSchemaStmt_21: i32 = 1333;
pub const R_AlterObjectSchemaStmt_22: i32 = 1334;
pub const R_AlterObjectSchemaStmt_23: i32 = 1335;
pub const R_AlterObjectSchemaStmt_24: i32 = 1336;
pub const R_AlterObjectSchemaStmt_25: i32 = 1337;
pub const R_AlterObjectSchemaStmt_26: i32 = 1338;
pub const R_AlterObjectSchemaStmt_27: i32 = 1339;
pub const R_AlterOperatorStmt_1: i32 = 1340;
pub const R_operator_def_list_1: i32 = 1341;
pub const R_operator_def_list_2: i32 = 1342;
pub const R_operator_def_elem_1: i32 = 1343;
pub const R_operator_def_elem_2: i32 = 1344;
pub const R_operator_def_arg_1: i32 = 1345;
pub const R_operator_def_arg_2: i32 = 1346;
pub const R_operator_def_arg_3: i32 = 1347;
pub const R_operator_def_arg_4: i32 = 1348;
pub const R_operator_def_arg_5: i32 = 1349;
pub const R_AlterTypeStmt_1: i32 = 1350;
pub const R_AlterOwnerStmt_1: i32 = 1351;
pub const R_AlterOwnerStmt_2: i32 = 1352;
pub const R_AlterOwnerStmt_3: i32 = 1353;
pub const R_AlterOwnerStmt_4: i32 = 1354;
pub const R_AlterOwnerStmt_5: i32 = 1355;
pub const R_AlterOwnerStmt_6: i32 = 1356;
pub const R_AlterOwnerStmt_7: i32 = 1357;
pub const R_AlterOwnerStmt_8: i32 = 1358;
pub const R_AlterOwnerStmt_9: i32 = 1359;
pub const R_AlterOwnerStmt_10: i32 = 1360;
pub const R_AlterOwnerStmt_11: i32 = 1361;
pub const R_AlterOwnerStmt_12: i32 = 1362;
pub const R_AlterOwnerStmt_13: i32 = 1363;
pub const R_AlterOwnerStmt_14: i32 = 1364;
pub const R_AlterOwnerStmt_15: i32 = 1365;
pub const R_AlterOwnerStmt_16: i32 = 1366;
pub const R_AlterOwnerStmt_17: i32 = 1367;
pub const R_AlterOwnerStmt_18: i32 = 1368;
pub const R_AlterOwnerStmt_19: i32 = 1369;
pub const R_AlterOwnerStmt_20: i32 = 1370;
pub const R_AlterOwnerStmt_21: i32 = 1371;
pub const R_AlterOwnerStmt_22: i32 = 1372;
pub const R_AlterOwnerStmt_23: i32 = 1373;
pub const R_AlterOwnerStmt_24: i32 = 1374;
pub const R_CreatePublicationStmt_1: i32 = 1375;
pub const R_CreatePublicationStmt_2: i32 = 1376;
pub const R_CreatePublicationStmt_3: i32 = 1377;
pub const R_PublicationObjSpec_1: i32 = 1378;
pub const R_PublicationObjSpec_2: i32 = 1379;
pub const R_PublicationObjSpec_3: i32 = 1380;
pub const R_PublicationObjSpec_4: i32 = 1381;
pub const R_PublicationObjSpec_5: i32 = 1382;
pub const R_PublicationObjSpec_6: i32 = 1383;
pub const R_PublicationObjSpec_7: i32 = 1384;
pub const R_pub_obj_list_1: i32 = 1385;
pub const R_pub_obj_list_2: i32 = 1386;
pub const R_AlterPublicationStmt_1: i32 = 1387;
pub const R_AlterPublicationStmt_2: i32 = 1388;
pub const R_AlterPublicationStmt_3: i32 = 1389;
pub const R_AlterPublicationStmt_4: i32 = 1390;
pub const R_CreateSubscriptionStmt_1: i32 = 1391;
pub const R_AlterSubscriptionStmt_1: i32 = 1392;
pub const R_AlterSubscriptionStmt_2: i32 = 1393;
pub const R_AlterSubscriptionStmt_3: i32 = 1394;
pub const R_AlterSubscriptionStmt_4: i32 = 1395;
pub const R_AlterSubscriptionStmt_5: i32 = 1396;
pub const R_AlterSubscriptionStmt_6: i32 = 1397;
pub const R_AlterSubscriptionStmt_7: i32 = 1398;
pub const R_AlterSubscriptionStmt_8: i32 = 1399;
pub const R_AlterSubscriptionStmt_9: i32 = 1400;
pub const R_DropSubscriptionStmt_1: i32 = 1401;
pub const R_DropSubscriptionStmt_2: i32 = 1402;
pub const R_RuleStmt_1: i32 = 1403;
pub const R_RuleActionList_1: i32 = 1404;
pub const R_RuleActionList_2: i32 = 1405;
pub const R_RuleActionList_3: i32 = 1406;
pub const R_RuleActionMulti_1: i32 = 1407;
pub const R_RuleActionMulti_2: i32 = 1408;
pub const R_RuleActionStmt_1: i32 = 1409;
pub const R_RuleActionStmt_2: i32 = 1410;
pub const R_RuleActionStmt_3: i32 = 1411;
pub const R_RuleActionStmt_4: i32 = 1412;
pub const R_RuleActionStmt_5: i32 = 1413;
pub const R_RuleActionStmtOrEmpty_1: i32 = 1414;
pub const R_RuleActionStmtOrEmpty_2: i32 = 1415;
pub const R_event_1: i32 = 1416;
pub const R_event_2: i32 = 1417;
pub const R_event_3: i32 = 1418;
pub const R_event_4: i32 = 1419;
pub const R_opt_instead_1: i32 = 1420;
pub const R_opt_instead_2: i32 = 1421;
pub const R_opt_instead_3: i32 = 1422;
pub const R_NotifyStmt_1: i32 = 1423;
pub const R_notify_payload_1: i32 = 1424;
pub const R_notify_payload_2: i32 = 1425;
pub const R_ListenStmt_1: i32 = 1426;
pub const R_UnlistenStmt_1: i32 = 1427;
pub const R_UnlistenStmt_2: i32 = 1428;
pub const R_TransactionStmt_1: i32 = 1429;
pub const R_TransactionStmt_2: i32 = 1430;
pub const R_TransactionStmt_3: i32 = 1431;
pub const R_TransactionStmt_4: i32 = 1432;
pub const R_TransactionStmt_5: i32 = 1433;
pub const R_TransactionStmt_6: i32 = 1434;
pub const R_TransactionStmt_7: i32 = 1435;
pub const R_TransactionStmt_8: i32 = 1436;
pub const R_TransactionStmt_9: i32 = 1437;
pub const R_TransactionStmt_10: i32 = 1438;
pub const R_TransactionStmt_11: i32 = 1439;
pub const R_TransactionStmt_12: i32 = 1440;
pub const R_TransactionStmtLegacy_1: i32 = 1441;
pub const R_TransactionStmtLegacy_2: i32 = 1442;
pub const R_opt_transaction_1: i32 = 1443;
pub const R_opt_transaction_2: i32 = 1444;
pub const R_opt_transaction_3: i32 = 1445;
pub const R_transaction_mode_item_1: i32 = 1446;
pub const R_transaction_mode_item_2: i32 = 1447;
pub const R_transaction_mode_item_3: i32 = 1448;
pub const R_transaction_mode_item_4: i32 = 1449;
pub const R_transaction_mode_item_5: i32 = 1450;
pub const R_transaction_mode_list_1: i32 = 1451;
pub const R_transaction_mode_list_2: i32 = 1452;
pub const R_transaction_mode_list_3: i32 = 1453;
pub const R_transaction_mode_list_or_empty_1: i32 = 1454;
pub const R_transaction_mode_list_or_empty_2: i32 = 1455;
pub const R_opt_transaction_chain_1: i32 = 1456;
pub const R_opt_transaction_chain_2: i32 = 1457;
pub const R_opt_transaction_chain_3: i32 = 1458;
pub const R_ViewStmt_1: i32 = 1459;
pub const R_ViewStmt_2: i32 = 1460;
pub const R_ViewStmt_3: i32 = 1461;
pub const R_ViewStmt_4: i32 = 1462;
pub const R_opt_check_option_1: i32 = 1463;
pub const R_opt_check_option_2: i32 = 1464;
pub const R_opt_check_option_3: i32 = 1465;
pub const R_opt_check_option_4: i32 = 1466;
pub const R_LoadStmt_1: i32 = 1467;
pub const R_CreatedbStmt_1: i32 = 1468;
pub const R_createdb_opt_list_1: i32 = 1469;
pub const R_createdb_opt_list_2: i32 = 1470;
pub const R_createdb_opt_items_1: i32 = 1471;
pub const R_createdb_opt_items_2: i32 = 1472;
pub const R_createdb_opt_item_1: i32 = 1473;
pub const R_createdb_opt_item_2: i32 = 1474;
pub const R_createdb_opt_item_3: i32 = 1475;
pub const R_createdb_opt_name_1: i32 = 1476;
pub const R_createdb_opt_name_2: i32 = 1477;
pub const R_createdb_opt_name_3: i32 = 1478;
pub const R_createdb_opt_name_4: i32 = 1479;
pub const R_createdb_opt_name_5: i32 = 1480;
pub const R_createdb_opt_name_6: i32 = 1481;
pub const R_createdb_opt_name_7: i32 = 1482;
pub const R_opt_equal_1: i32 = 1483;
pub const R_opt_equal_2: i32 = 1484;
pub const R_AlterDatabaseStmt_1: i32 = 1485;
pub const R_AlterDatabaseStmt_2: i32 = 1486;
pub const R_AlterDatabaseStmt_3: i32 = 1487;
pub const R_AlterDatabaseStmt_4: i32 = 1488;
pub const R_AlterDatabaseSetStmt_1: i32 = 1489;
pub const R_DropdbStmt_1: i32 = 1490;
pub const R_DropdbStmt_2: i32 = 1491;
pub const R_DropdbStmt_3: i32 = 1492;
pub const R_DropdbStmt_4: i32 = 1493;
pub const R_drop_option_list_1: i32 = 1494;
pub const R_drop_option_list_2: i32 = 1495;
pub const R_drop_option_1: i32 = 1496;
pub const R_AlterCollationStmt_1: i32 = 1497;
pub const R_AlterSystemStmt_1: i32 = 1498;
pub const R_AlterSystemStmt_2: i32 = 1499;
pub const R_CreateDomainStmt_1: i32 = 1500;
pub const R_AlterDomainStmt_1: i32 = 1501;
pub const R_AlterDomainStmt_2: i32 = 1502;
pub const R_AlterDomainStmt_3: i32 = 1503;
pub const R_AlterDomainStmt_4: i32 = 1504;
pub const R_AlterDomainStmt_5: i32 = 1505;
pub const R_AlterDomainStmt_6: i32 = 1506;
pub const R_AlterDomainStmt_7: i32 = 1507;
pub const R_opt_as_1: i32 = 1508;
pub const R_opt_as_2: i32 = 1509;
pub const R_AlterTSDictionaryStmt_1: i32 = 1510;
pub const R_AlterTSConfigurationStmt_1: i32 = 1511;
pub const R_AlterTSConfigurationStmt_2: i32 = 1512;
pub const R_AlterTSConfigurationStmt_3: i32 = 1513;
pub const R_AlterTSConfigurationStmt_4: i32 = 1514;
pub const R_AlterTSConfigurationStmt_5: i32 = 1515;
pub const R_AlterTSConfigurationStmt_6: i32 = 1516;
pub const R_any_with_1: i32 = 1517;
pub const R_any_with_2: i32 = 1518;
pub const R_CreateConversionStmt_1: i32 = 1519;
pub const R_ClusterStmt_1: i32 = 1520;
pub const R_ClusterStmt_2: i32 = 1521;
pub const R_ClusterStmt_3: i32 = 1522;
pub const R_ClusterStmt_4: i32 = 1523;
pub const R_cluster_index_specification_1: i32 = 1524;
pub const R_cluster_index_specification_2: i32 = 1525;
pub const R_VacuumStmt_1: i32 = 1526;
pub const R_VacuumStmt_2: i32 = 1527;
pub const R_AnalyzeStmt_1: i32 = 1528;
pub const R_AnalyzeStmt_2: i32 = 1529;
pub const R_utility_option_list_1: i32 = 1530;
pub const R_utility_option_list_2: i32 = 1531;
pub const R_analyze_keyword_1: i32 = 1532;
pub const R_analyze_keyword_2: i32 = 1533;
pub const R_utility_option_elem_1: i32 = 1534;
pub const R_utility_option_name_1: i32 = 1535;
pub const R_utility_option_name_2: i32 = 1536;
pub const R_utility_option_name_3: i32 = 1537;
pub const R_utility_option_arg_1: i32 = 1538;
pub const R_utility_option_arg_2: i32 = 1539;
pub const R_utility_option_arg_3: i32 = 1540;
pub const R_opt_analyze_1: i32 = 1541;
pub const R_opt_analyze_2: i32 = 1542;
pub const R_opt_verbose_1: i32 = 1543;
pub const R_opt_verbose_2: i32 = 1544;
pub const R_opt_full_1: i32 = 1545;
pub const R_opt_full_2: i32 = 1546;
pub const R_opt_freeze_1: i32 = 1547;
pub const R_opt_freeze_2: i32 = 1548;
pub const R_opt_name_list_1: i32 = 1549;
pub const R_opt_name_list_2: i32 = 1550;
pub const R_vacuum_relation_1: i32 = 1551;
pub const R_vacuum_relation_list_1: i32 = 1552;
pub const R_vacuum_relation_list_2: i32 = 1553;
pub const R_opt_vacuum_relation_list_1: i32 = 1554;
pub const R_opt_vacuum_relation_list_2: i32 = 1555;
pub const R_ExplainStmt_1: i32 = 1556;
pub const R_ExplainStmt_2: i32 = 1557;
pub const R_ExplainStmt_3: i32 = 1558;
pub const R_ExplainStmt_4: i32 = 1559;
pub const R_ExplainableStmt_1: i32 = 1560;
pub const R_ExplainableStmt_2: i32 = 1561;
pub const R_ExplainableStmt_3: i32 = 1562;
pub const R_ExplainableStmt_4: i32 = 1563;
pub const R_ExplainableStmt_5: i32 = 1564;
pub const R_ExplainableStmt_6: i32 = 1565;
pub const R_ExplainableStmt_7: i32 = 1566;
pub const R_ExplainableStmt_8: i32 = 1567;
pub const R_ExplainableStmt_9: i32 = 1568;
pub const R_ExplainableStmt_10: i32 = 1569;
pub const R_PrepareStmt_1: i32 = 1570;
pub const R_prep_type_clause_1: i32 = 1571;
pub const R_prep_type_clause_2: i32 = 1572;
pub const R_PreparableStmt_1: i32 = 1573;
pub const R_PreparableStmt_2: i32 = 1574;
pub const R_PreparableStmt_3: i32 = 1575;
pub const R_PreparableStmt_4: i32 = 1576;
pub const R_PreparableStmt_5: i32 = 1577;
pub const R_ExecuteStmt_1: i32 = 1578;
pub const R_ExecuteStmt_2: i32 = 1579;
pub const R_ExecuteStmt_3: i32 = 1580;
pub const R_execute_param_clause_1: i32 = 1581;
pub const R_execute_param_clause_2: i32 = 1582;
pub const R_DeallocateStmt_1: i32 = 1583;
pub const R_DeallocateStmt_2: i32 = 1584;
pub const R_DeallocateStmt_3: i32 = 1585;
pub const R_DeallocateStmt_4: i32 = 1586;
pub const R_InsertStmt_1: i32 = 1587;
pub const R_insert_target_1: i32 = 1588;
pub const R_insert_target_2: i32 = 1589;
pub const R_insert_rest_1: i32 = 1590;
pub const R_insert_rest_2: i32 = 1591;
pub const R_insert_rest_3: i32 = 1592;
pub const R_insert_rest_4: i32 = 1593;
pub const R_insert_rest_5: i32 = 1594;
pub const R_override_kind_1: i32 = 1595;
pub const R_override_kind_2: i32 = 1596;
pub const R_insert_column_list_1: i32 = 1597;
pub const R_insert_column_list_2: i32 = 1598;
pub const R_insert_column_item_1: i32 = 1599;
pub const R_opt_on_conflict_1: i32 = 1600;
pub const R_opt_on_conflict_2: i32 = 1601;
pub const R_opt_on_conflict_3: i32 = 1602;
pub const R_opt_conf_expr_1: i32 = 1603;
pub const R_opt_conf_expr_2: i32 = 1604;
pub const R_opt_conf_expr_3: i32 = 1605;
pub const R_returning_clause_1: i32 = 1606;
pub const R_returning_clause_2: i32 = 1607;
pub const R_DeleteStmt_1: i32 = 1608;
pub const R_using_clause_1: i32 = 1609;
pub const R_using_clause_2: i32 = 1610;
pub const R_LockStmt_1: i32 = 1611;
pub const R_opt_lock_1: i32 = 1612;
pub const R_opt_lock_2: i32 = 1613;
pub const R_lock_type_1: i32 = 1614;
pub const R_lock_type_2: i32 = 1615;
pub const R_lock_type_3: i32 = 1616;
pub const R_lock_type_4: i32 = 1617;
pub const R_lock_type_5: i32 = 1618;
pub const R_lock_type_6: i32 = 1619;
pub const R_lock_type_7: i32 = 1620;
pub const R_lock_type_8: i32 = 1621;
pub const R_opt_nowait_1: i32 = 1622;
pub const R_opt_nowait_2: i32 = 1623;
pub const R_opt_nowait_or_skip_1: i32 = 1624;
pub const R_opt_nowait_or_skip_2: i32 = 1625;
pub const R_opt_nowait_or_skip_3: i32 = 1626;
pub const R_UpdateStmt_1: i32 = 1627;
pub const R_set_clause_list_1: i32 = 1628;
pub const R_set_clause_list_2: i32 = 1629;
pub const R_set_clause_1: i32 = 1630;
pub const R_set_clause_2: i32 = 1631;
pub const R_set_target_1: i32 = 1632;
pub const R_set_target_list_1: i32 = 1633;
pub const R_set_target_list_2: i32 = 1634;
pub const R_MergeStmt_1: i32 = 1635;
pub const R_merge_when_list_1: i32 = 1636;
pub const R_merge_when_list_2: i32 = 1637;
pub const R_merge_when_clause_1: i32 = 1638;
pub const R_merge_when_clause_2: i32 = 1639;
pub const R_merge_when_clause_3: i32 = 1640;
pub const R_merge_when_clause_4: i32 = 1641;
pub const R_merge_when_clause_5: i32 = 1642;
pub const R_opt_merge_when_condition_1: i32 = 1643;
pub const R_opt_merge_when_condition_2: i32 = 1644;
pub const R_merge_update_1: i32 = 1645;
pub const R_merge_delete_1: i32 = 1646;
pub const R_merge_insert_1: i32 = 1647;
pub const R_merge_insert_2: i32 = 1648;
pub const R_merge_insert_3: i32 = 1649;
pub const R_merge_insert_4: i32 = 1650;
pub const R_merge_insert_5: i32 = 1651;
pub const R_merge_values_clause_1: i32 = 1652;
pub const R_DeclareCursorStmt_1: i32 = 1653;
pub const R_cursor_name_1: i32 = 1654;
pub const R_cursor_options_1: i32 = 1655;
pub const R_cursor_options_2: i32 = 1656;
pub const R_cursor_options_3: i32 = 1657;
pub const R_cursor_options_4: i32 = 1658;
pub const R_cursor_options_5: i32 = 1659;
pub const R_cursor_options_6: i32 = 1660;
pub const R_opt_hold_1: i32 = 1661;
pub const R_opt_hold_2: i32 = 1662;
pub const R_opt_hold_3: i32 = 1663;
pub const R_SelectStmt_1: i32 = 1664;
pub const R_SelectStmt_2: i32 = 1665;
pub const R_select_with_parens_1: i32 = 1666;
pub const R_select_with_parens_2: i32 = 1667;
pub const R_select_no_parens_1: i32 = 1668;
pub const R_select_no_parens_2: i32 = 1669;
pub const R_select_no_parens_3: i32 = 1670;
pub const R_select_no_parens_4: i32 = 1671;
pub const R_select_no_parens_5: i32 = 1672;
pub const R_select_no_parens_6: i32 = 1673;
pub const R_select_no_parens_7: i32 = 1674;
pub const R_select_no_parens_8: i32 = 1675;
pub const R_select_clause_1: i32 = 1676;
pub const R_select_clause_2: i32 = 1677;
pub const R_simple_select_1: i32 = 1678;
pub const R_simple_select_2: i32 = 1679;
pub const R_simple_select_3: i32 = 1680;
pub const R_simple_select_4: i32 = 1681;
pub const R_simple_select_5: i32 = 1682;
pub const R_simple_select_6: i32 = 1683;
pub const R_simple_select_7: i32 = 1684;
pub const R_with_clause_1: i32 = 1685;
pub const R_with_clause_2: i32 = 1686;
pub const R_with_clause_3: i32 = 1687;
pub const R_cte_list_1: i32 = 1688;
pub const R_cte_list_2: i32 = 1689;
pub const R_common_table_expr_1: i32 = 1690;
pub const R_opt_materialized_1: i32 = 1691;
pub const R_opt_materialized_2: i32 = 1692;
pub const R_opt_materialized_3: i32 = 1693;
pub const R_opt_search_clause_1: i32 = 1694;
pub const R_opt_search_clause_2: i32 = 1695;
pub const R_opt_search_clause_3: i32 = 1696;
pub const R_opt_cycle_clause_1: i32 = 1697;
pub const R_opt_cycle_clause_2: i32 = 1698;
pub const R_opt_cycle_clause_3: i32 = 1699;
pub const R_opt_with_clause_1: i32 = 1700;
pub const R_opt_with_clause_2: i32 = 1701;
pub const R_into_clause_1: i32 = 1702;
pub const R_into_clause_2: i32 = 1703;
pub const R_OptTempTableName_1: i32 = 1704;
pub const R_OptTempTableName_2: i32 = 1705;
pub const R_OptTempTableName_3: i32 = 1706;
pub const R_OptTempTableName_4: i32 = 1707;
pub const R_OptTempTableName_5: i32 = 1708;
pub const R_OptTempTableName_6: i32 = 1709;
pub const R_OptTempTableName_7: i32 = 1710;
pub const R_OptTempTableName_8: i32 = 1711;
pub const R_OptTempTableName_9: i32 = 1712;
pub const R_opt_table_1: i32 = 1713;
pub const R_opt_table_2: i32 = 1714;
pub const R_set_quantifier_1: i32 = 1715;
pub const R_set_quantifier_2: i32 = 1716;
pub const R_set_quantifier_3: i32 = 1717;
pub const R_distinct_clause_1: i32 = 1718;
pub const R_distinct_clause_2: i32 = 1719;
pub const R_opt_all_clause_1: i32 = 1720;
pub const R_opt_all_clause_2: i32 = 1721;
pub const R_opt_distinct_clause_1: i32 = 1722;
pub const R_opt_distinct_clause_2: i32 = 1723;
pub const R_opt_sort_clause_1: i32 = 1724;
pub const R_opt_sort_clause_2: i32 = 1725;
pub const R_sort_clause_1: i32 = 1726;
pub const R_sortby_list_1: i32 = 1727;
pub const R_sortby_list_2: i32 = 1728;
pub const R_sortby_1: i32 = 1729;
pub const R_sortby_2: i32 = 1730;
pub const R_select_limit_1: i32 = 1731;
pub const R_select_limit_2: i32 = 1732;
pub const R_select_limit_3: i32 = 1733;
pub const R_select_limit_4: i32 = 1734;
pub const R_opt_select_limit_1: i32 = 1735;
pub const R_opt_select_limit_2: i32 = 1736;
pub const R_limit_clause_1: i32 = 1737;
pub const R_limit_clause_2: i32 = 1738;
pub const R_limit_clause_3: i32 = 1739;
pub const R_limit_clause_4: i32 = 1740;
pub const R_limit_clause_5: i32 = 1741;
pub const R_limit_clause_6: i32 = 1742;
pub const R_offset_clause_1: i32 = 1743;
pub const R_offset_clause_2: i32 = 1744;
pub const R_select_limit_value_1: i32 = 1745;
pub const R_select_limit_value_2: i32 = 1746;
pub const R_select_offset_value_1: i32 = 1747;
pub const R_select_fetch_first_value_1: i32 = 1748;
pub const R_select_fetch_first_value_2: i32 = 1749;
pub const R_select_fetch_first_value_3: i32 = 1750;
pub const R_I_or_F_const_1: i32 = 1751;
pub const R_I_or_F_const_2: i32 = 1752;
pub const R_row_or_rows_1: i32 = 1753;
pub const R_row_or_rows_2: i32 = 1754;
pub const R_first_or_next_1: i32 = 1755;
pub const R_first_or_next_2: i32 = 1756;
pub const R_group_clause_1: i32 = 1757;
pub const R_group_clause_2: i32 = 1758;
pub const R_group_by_list_1: i32 = 1759;
pub const R_group_by_list_2: i32 = 1760;
pub const R_group_by_item_1: i32 = 1761;
pub const R_group_by_item_2: i32 = 1762;
pub const R_group_by_item_3: i32 = 1763;
pub const R_group_by_item_4: i32 = 1764;
pub const R_group_by_item_5: i32 = 1765;
pub const R_empty_grouping_set_1: i32 = 1766;
pub const R_rollup_clause_1: i32 = 1767;
pub const R_cube_clause_1: i32 = 1768;
pub const R_grouping_sets_clause_1: i32 = 1769;
pub const R_having_clause_1: i32 = 1770;
pub const R_having_clause_2: i32 = 1771;
pub const R_for_locking_clause_1: i32 = 1772;
pub const R_for_locking_clause_2: i32 = 1773;
pub const R_opt_for_locking_clause_1: i32 = 1774;
pub const R_opt_for_locking_clause_2: i32 = 1775;
pub const R_for_locking_items_1: i32 = 1776;
pub const R_for_locking_items_2: i32 = 1777;
pub const R_for_locking_item_1: i32 = 1778;
pub const R_for_locking_strength_1: i32 = 1779;
pub const R_for_locking_strength_2: i32 = 1780;
pub const R_for_locking_strength_3: i32 = 1781;
pub const R_for_locking_strength_4: i32 = 1782;
pub const R_locked_rels_list_1: i32 = 1783;
pub const R_locked_rels_list_2: i32 = 1784;
pub const R_values_clause_1: i32 = 1785;
pub const R_values_clause_2: i32 = 1786;
pub const R_from_clause_1: i32 = 1787;
pub const R_from_clause_2: i32 = 1788;
pub const R_from_list_1: i32 = 1789;
pub const R_from_list_2: i32 = 1790;
pub const R_table_ref_1: i32 = 1791;
pub const R_table_ref_2: i32 = 1792;
pub const R_table_ref_3: i32 = 1793;
pub const R_table_ref_4: i32 = 1794;
pub const R_table_ref_5: i32 = 1795;
pub const R_table_ref_6: i32 = 1796;
pub const R_table_ref_7: i32 = 1797;
pub const R_table_ref_8: i32 = 1798;
pub const R_table_ref_9: i32 = 1799;
pub const R_table_ref_10: i32 = 1800;
pub const R_joined_table_1: i32 = 1801;
pub const R_joined_table_2: i32 = 1802;
pub const R_joined_table_3: i32 = 1803;
pub const R_joined_table_4: i32 = 1804;
pub const R_joined_table_5: i32 = 1805;
pub const R_joined_table_6: i32 = 1806;
pub const R_alias_clause_1: i32 = 1807;
pub const R_alias_clause_2: i32 = 1808;
pub const R_alias_clause_3: i32 = 1809;
pub const R_alias_clause_4: i32 = 1810;
pub const R_opt_alias_clause_1: i32 = 1811;
pub const R_opt_alias_clause_2: i32 = 1812;
pub const R_opt_alias_clause_for_join_using_1: i32 = 1813;
pub const R_opt_alias_clause_for_join_using_2: i32 = 1814;
pub const R_func_alias_clause_1: i32 = 1815;
pub const R_func_alias_clause_2: i32 = 1816;
pub const R_func_alias_clause_3: i32 = 1817;
pub const R_func_alias_clause_4: i32 = 1818;
pub const R_func_alias_clause_5: i32 = 1819;
pub const R_join_type_1: i32 = 1820;
pub const R_join_type_2: i32 = 1821;
pub const R_join_type_3: i32 = 1822;
pub const R_join_type_4: i32 = 1823;
pub const R_opt_outer_1: i32 = 1824;
pub const R_opt_outer_2: i32 = 1825;
pub const R_join_qual_1: i32 = 1826;
pub const R_join_qual_2: i32 = 1827;
pub const R_relation_expr_1: i32 = 1828;
pub const R_relation_expr_2: i32 = 1829;
pub const R_extended_relation_expr_1: i32 = 1830;
pub const R_extended_relation_expr_2: i32 = 1831;
pub const R_extended_relation_expr_3: i32 = 1832;
pub const R_relation_expr_list_1: i32 = 1833;
pub const R_relation_expr_list_2: i32 = 1834;
pub const R_relation_expr_opt_alias_1: i32 = 1835;
pub const R_relation_expr_opt_alias_2: i32 = 1836;
pub const R_relation_expr_opt_alias_3: i32 = 1837;
pub const R_tablesample_clause_1: i32 = 1838;
pub const R_opt_repeatable_clause_1: i32 = 1839;
pub const R_opt_repeatable_clause_2: i32 = 1840;
pub const R_func_table_1: i32 = 1841;
pub const R_func_table_2: i32 = 1842;
pub const R_rowsfrom_item_1: i32 = 1843;
pub const R_rowsfrom_list_1: i32 = 1844;
pub const R_rowsfrom_list_2: i32 = 1845;
pub const R_opt_col_def_list_1: i32 = 1846;
pub const R_opt_col_def_list_2: i32 = 1847;
pub const R_opt_ordinality_1: i32 = 1848;
pub const R_opt_ordinality_2: i32 = 1849;
pub const R_where_clause_1: i32 = 1850;
pub const R_where_clause_2: i32 = 1851;
pub const R_where_or_current_clause_1: i32 = 1852;
pub const R_where_or_current_clause_2: i32 = 1853;
pub const R_where_or_current_clause_3: i32 = 1854;
pub const R_OptTableFuncElementList_1: i32 = 1855;
pub const R_OptTableFuncElementList_2: i32 = 1856;
pub const R_TableFuncElementList_1: i32 = 1857;
pub const R_TableFuncElementList_2: i32 = 1858;
pub const R_TableFuncElement_1: i32 = 1859;
pub const R_xmltable_1: i32 = 1860;
pub const R_xmltable_2: i32 = 1861;
pub const R_xmltable_column_list_1: i32 = 1862;
pub const R_xmltable_column_list_2: i32 = 1863;
pub const R_xmltable_column_el_1: i32 = 1864;
pub const R_xmltable_column_el_2: i32 = 1865;
pub const R_xmltable_column_el_3: i32 = 1866;
pub const R_xmltable_column_option_list_1: i32 = 1867;
pub const R_xmltable_column_option_list_2: i32 = 1868;
pub const R_xmltable_column_option_el_1: i32 = 1869;
pub const R_xmltable_column_option_el_2: i32 = 1870;
pub const R_xmltable_column_option_el_3: i32 = 1871;
pub const R_xmltable_column_option_el_4: i32 = 1872;
pub const R_xml_namespace_list_1: i32 = 1873;
pub const R_xml_namespace_list_2: i32 = 1874;
pub const R_xml_namespace_el_1: i32 = 1875;
pub const R_xml_namespace_el_2: i32 = 1876;
pub const R_Typename_1: i32 = 1877;
pub const R_Typename_2: i32 = 1878;
pub const R_Typename_3: i32 = 1879;
pub const R_Typename_4: i32 = 1880;
pub const R_Typename_5: i32 = 1881;
pub const R_Typename_6: i32 = 1882;
pub const R_opt_array_bounds_1: i32 = 1883;
pub const R_opt_array_bounds_2: i32 = 1884;
pub const R_opt_array_bounds_3: i32 = 1885;
pub const R_SimpleTypename_1: i32 = 1886;
pub const R_SimpleTypename_2: i32 = 1887;
pub const R_SimpleTypename_3: i32 = 1888;
pub const R_SimpleTypename_4: i32 = 1889;
pub const R_SimpleTypename_5: i32 = 1890;
pub const R_SimpleTypename_6: i32 = 1891;
pub const R_SimpleTypename_7: i32 = 1892;
pub const R_ConstTypename_1: i32 = 1893;
pub const R_ConstTypename_2: i32 = 1894;
pub const R_ConstTypename_3: i32 = 1895;
pub const R_ConstTypename_4: i32 = 1896;
pub const R_GenericType_1: i32 = 1897;
pub const R_GenericType_2: i32 = 1898;
pub const R_opt_type_modifiers_1: i32 = 1899;
pub const R_opt_type_modifiers_2: i32 = 1900;
pub const R_Numeric_1: i32 = 1901;
pub const R_Numeric_2: i32 = 1902;
pub const R_Numeric_3: i32 = 1903;
pub const R_Numeric_4: i32 = 1904;
pub const R_Numeric_5: i32 = 1905;
pub const R_Numeric_6: i32 = 1906;
pub const R_Numeric_7: i32 = 1907;
pub const R_Numeric_8: i32 = 1908;
pub const R_Numeric_9: i32 = 1909;
pub const R_Numeric_10: i32 = 1910;
pub const R_Numeric_11: i32 = 1911;
pub const R_opt_float_1: i32 = 1912;
pub const R_opt_float_2: i32 = 1913;
pub const R_Bit_1: i32 = 1914;
pub const R_Bit_2: i32 = 1915;
pub const R_ConstBit_1: i32 = 1916;
pub const R_ConstBit_2: i32 = 1917;
pub const R_BitWithLength_1: i32 = 1918;
pub const R_BitWithoutLength_1: i32 = 1919;
pub const R_Character_1: i32 = 1920;
pub const R_Character_2: i32 = 1921;
pub const R_ConstCharacter_1: i32 = 1922;
pub const R_ConstCharacter_2: i32 = 1923;
pub const R_CharacterWithLength_1: i32 = 1924;
pub const R_CharacterWithoutLength_1: i32 = 1925;
pub const R_character_1: i32 = 1926;
pub const R_character_2: i32 = 1927;
pub const R_character_3: i32 = 1928;
pub const R_character_4: i32 = 1929;
pub const R_character_5: i32 = 1930;
pub const R_character_6: i32 = 1931;
pub const R_opt_varying_1: i32 = 1932;
pub const R_opt_varying_2: i32 = 1933;
pub const R_ConstDatetime_1: i32 = 1934;
pub const R_ConstDatetime_2: i32 = 1935;
pub const R_ConstDatetime_3: i32 = 1936;
pub const R_ConstDatetime_4: i32 = 1937;
pub const R_ConstInterval_1: i32 = 1938;
pub const R_opt_timezone_1: i32 = 1939;
pub const R_opt_timezone_2: i32 = 1940;
pub const R_opt_timezone_3: i32 = 1941;
pub const R_opt_interval_1: i32 = 1942;
pub const R_opt_interval_2: i32 = 1943;
pub const R_opt_interval_3: i32 = 1944;
pub const R_opt_interval_4: i32 = 1945;
pub const R_opt_interval_5: i32 = 1946;
pub const R_opt_interval_6: i32 = 1947;
pub const R_opt_interval_7: i32 = 1948;
pub const R_opt_interval_8: i32 = 1949;
pub const R_opt_interval_9: i32 = 1950;
pub const R_opt_interval_10: i32 = 1951;
pub const R_opt_interval_11: i32 = 1952;
pub const R_opt_interval_12: i32 = 1953;
pub const R_opt_interval_13: i32 = 1954;
pub const R_opt_interval_14: i32 = 1955;
pub const R_interval_second_1: i32 = 1956;
pub const R_interval_second_2: i32 = 1957;
pub const R_a_expr_1: i32 = 1958;
pub const R_a_expr_2: i32 = 1959;
pub const R_a_expr_3: i32 = 1960;
pub const R_a_expr_4: i32 = 1961;
pub const R_a_expr_5: i32 = 1962;
pub const R_a_expr_6: i32 = 1963;
pub const R_a_expr_7: i32 = 1964;
pub const R_a_expr_8: i32 = 1965;
pub const R_a_expr_9: i32 = 1966;
pub const R_a_expr_10: i32 = 1967;
pub const R_a_expr_11: i32 = 1968;
pub const R_a_expr_12: i32 = 1969;
pub const R_a_expr_13: i32 = 1970;
pub const R_a_expr_14: i32 = 1971;
pub const R_a_expr_15: i32 = 1972;
pub const R_a_expr_16: i32 = 1973;
pub const R_a_expr_17: i32 = 1974;
pub const R_a_expr_18: i32 = 1975;
pub const R_a_expr_19: i32 = 1976;
pub const R_a_expr_20: i32 = 1977;
pub const R_a_expr_21: i32 = 1978;
pub const R_a_expr_22: i32 = 1979;
pub const R_a_expr_23: i32 = 1980;
pub const R_a_expr_24: i32 = 1981;
pub const R_a_expr_25: i32 = 1982;
pub const R_a_expr_26: i32 = 1983;
pub const R_a_expr_27: i32 = 1984;
pub const R_a_expr_28: i32 = 1985;
pub const R_a_expr_29: i32 = 1986;
pub const R_a_expr_30: i32 = 1987;
pub const R_a_expr_31: i32 = 1988;
pub const R_a_expr_32: i32 = 1989;
pub const R_a_expr_33: i32 = 1990;
pub const R_a_expr_34: i32 = 1991;
pub const R_a_expr_35: i32 = 1992;
pub const R_a_expr_36: i32 = 1993;
pub const R_a_expr_37: i32 = 1994;
pub const R_a_expr_38: i32 = 1995;
pub const R_a_expr_39: i32 = 1996;
pub const R_a_expr_40: i32 = 1997;
pub const R_a_expr_41: i32 = 1998;
pub const R_a_expr_42: i32 = 1999;
pub const R_a_expr_43: i32 = 2000;
pub const R_a_expr_44: i32 = 2001;
pub const R_a_expr_45: i32 = 2002;
pub const R_a_expr_46: i32 = 2003;
pub const R_a_expr_47: i32 = 2004;
pub const R_a_expr_48: i32 = 2005;
pub const R_a_expr_49: i32 = 2006;
pub const R_a_expr_50: i32 = 2007;
pub const R_a_expr_51: i32 = 2008;
pub const R_a_expr_52: i32 = 2009;
pub const R_a_expr_53: i32 = 2010;
pub const R_a_expr_54: i32 = 2011;
pub const R_a_expr_55: i32 = 2012;
pub const R_a_expr_56: i32 = 2013;
pub const R_a_expr_57: i32 = 2014;
pub const R_a_expr_58: i32 = 2015;
pub const R_a_expr_59: i32 = 2016;
pub const R_a_expr_60: i32 = 2017;
pub const R_a_expr_61: i32 = 2018;
pub const R_a_expr_62: i32 = 2019;
pub const R_a_expr_63: i32 = 2020;
pub const R_a_expr_64: i32 = 2021;
pub const R_a_expr_65: i32 = 2022;
pub const R_a_expr_66: i32 = 2023;
pub const R_a_expr_67: i32 = 2024;
pub const R_b_expr_1: i32 = 2025;
pub const R_b_expr_2: i32 = 2026;
pub const R_b_expr_3: i32 = 2027;
pub const R_b_expr_4: i32 = 2028;
pub const R_b_expr_5: i32 = 2029;
pub const R_b_expr_6: i32 = 2030;
pub const R_b_expr_7: i32 = 2031;
pub const R_b_expr_8: i32 = 2032;
pub const R_b_expr_9: i32 = 2033;
pub const R_b_expr_10: i32 = 2034;
pub const R_b_expr_11: i32 = 2035;
pub const R_b_expr_12: i32 = 2036;
pub const R_b_expr_13: i32 = 2037;
pub const R_b_expr_14: i32 = 2038;
pub const R_b_expr_15: i32 = 2039;
pub const R_b_expr_16: i32 = 2040;
pub const R_b_expr_17: i32 = 2041;
pub const R_b_expr_18: i32 = 2042;
pub const R_b_expr_19: i32 = 2043;
pub const R_b_expr_20: i32 = 2044;
pub const R_b_expr_21: i32 = 2045;
pub const R_b_expr_22: i32 = 2046;
pub const R_c_expr_1: i32 = 2047;
pub const R_c_expr_2: i32 = 2048;
pub const R_c_expr_3: i32 = 2049;
pub const R_c_expr_4: i32 = 2050;
pub const R_c_expr_5: i32 = 2051;
pub const R_c_expr_6: i32 = 2052;
pub const R_c_expr_7: i32 = 2053;
pub const R_c_expr_8: i32 = 2054;
pub const R_c_expr_9: i32 = 2055;
pub const R_c_expr_10: i32 = 2056;
pub const R_c_expr_11: i32 = 2057;
pub const R_c_expr_12: i32 = 2058;
pub const R_c_expr_13: i32 = 2059;
pub const R_c_expr_14: i32 = 2060;
pub const R_func_application_1: i32 = 2061;
pub const R_func_application_2: i32 = 2062;
pub const R_func_application_3: i32 = 2063;
pub const R_func_application_4: i32 = 2064;
pub const R_func_application_5: i32 = 2065;
pub const R_func_application_6: i32 = 2066;
pub const R_func_application_7: i32 = 2067;
pub const R_func_expr_1: i32 = 2068;
pub const R_func_expr_2: i32 = 2069;
pub const R_func_expr_3: i32 = 2070;
pub const R_func_expr_windowless_1: i32 = 2071;
pub const R_func_expr_windowless_2: i32 = 2072;
pub const R_func_expr_windowless_3: i32 = 2073;
pub const R_func_expr_common_subexpr_1: i32 = 2074;
pub const R_func_expr_common_subexpr_2: i32 = 2075;
pub const R_func_expr_common_subexpr_3: i32 = 2076;
pub const R_func_expr_common_subexpr_4: i32 = 2077;
pub const R_func_expr_common_subexpr_5: i32 = 2078;
pub const R_func_expr_common_subexpr_6: i32 = 2079;
pub const R_func_expr_common_subexpr_7: i32 = 2080;
pub const R_func_expr_common_subexpr_8: i32 = 2081;
pub const R_func_expr_common_subexpr_9: i32 = 2082;
pub const R_func_expr_common_subexpr_10: i32 = 2083;
pub const R_func_expr_common_subexpr_11: i32 = 2084;
pub const R_func_expr_common_subexpr_12: i32 = 2085;
pub const R_func_expr_common_subexpr_13: i32 = 2086;
pub const R_func_expr_common_subexpr_14: i32 = 2087;
pub const R_func_expr_common_subexpr_15: i32 = 2088;
pub const R_func_expr_common_subexpr_16: i32 = 2089;
pub const R_func_expr_common_subexpr_17: i32 = 2090;
pub const R_func_expr_common_subexpr_18: i32 = 2091;
pub const R_func_expr_common_subexpr_19: i32 = 2092;
pub const R_func_expr_common_subexpr_20: i32 = 2093;
pub const R_func_expr_common_subexpr_21: i32 = 2094;
pub const R_func_expr_common_subexpr_22: i32 = 2095;
pub const R_func_expr_common_subexpr_23: i32 = 2096;
pub const R_func_expr_common_subexpr_24: i32 = 2097;
pub const R_func_expr_common_subexpr_25: i32 = 2098;
pub const R_func_expr_common_subexpr_26: i32 = 2099;
pub const R_func_expr_common_subexpr_27: i32 = 2100;
pub const R_func_expr_common_subexpr_28: i32 = 2101;
pub const R_func_expr_common_subexpr_29: i32 = 2102;
pub const R_func_expr_common_subexpr_30: i32 = 2103;
pub const R_func_expr_common_subexpr_31: i32 = 2104;
pub const R_func_expr_common_subexpr_32: i32 = 2105;
pub const R_func_expr_common_subexpr_33: i32 = 2106;
pub const R_func_expr_common_subexpr_34: i32 = 2107;
pub const R_func_expr_common_subexpr_35: i32 = 2108;
pub const R_func_expr_common_subexpr_36: i32 = 2109;
pub const R_func_expr_common_subexpr_37: i32 = 2110;
pub const R_func_expr_common_subexpr_38: i32 = 2111;
pub const R_func_expr_common_subexpr_39: i32 = 2112;
pub const R_func_expr_common_subexpr_40: i32 = 2113;
pub const R_func_expr_common_subexpr_41: i32 = 2114;
pub const R_func_expr_common_subexpr_42: i32 = 2115;
pub const R_func_expr_common_subexpr_43: i32 = 2116;
pub const R_func_expr_common_subexpr_44: i32 = 2117;
pub const R_func_expr_common_subexpr_45: i32 = 2118;
pub const R_func_expr_common_subexpr_46: i32 = 2119;
pub const R_func_expr_common_subexpr_47: i32 = 2120;
pub const R_func_expr_common_subexpr_48: i32 = 2121;
pub const R_func_expr_common_subexpr_49: i32 = 2122;
pub const R_func_expr_common_subexpr_50: i32 = 2123;
pub const R_func_expr_common_subexpr_51: i32 = 2124;
pub const R_func_expr_common_subexpr_52: i32 = 2125;
pub const R_func_expr_common_subexpr_53: i32 = 2126;
pub const R_xml_root_version_1: i32 = 2127;
pub const R_xml_root_version_2: i32 = 2128;
pub const R_opt_xml_root_standalone_1: i32 = 2129;
pub const R_opt_xml_root_standalone_2: i32 = 2130;
pub const R_opt_xml_root_standalone_3: i32 = 2131;
pub const R_opt_xml_root_standalone_4: i32 = 2132;
pub const R_xml_attributes_1: i32 = 2133;
pub const R_xml_attribute_list_1: i32 = 2134;
pub const R_xml_attribute_list_2: i32 = 2135;
pub const R_xml_attribute_el_1: i32 = 2136;
pub const R_xml_attribute_el_2: i32 = 2137;
pub const R_document_or_content_1: i32 = 2138;
pub const R_document_or_content_2: i32 = 2139;
pub const R_xml_indent_option_1: i32 = 2140;
pub const R_xml_indent_option_2: i32 = 2141;
pub const R_xml_indent_option_3: i32 = 2142;
pub const R_xml_whitespace_option_1: i32 = 2143;
pub const R_xml_whitespace_option_2: i32 = 2144;
pub const R_xml_whitespace_option_3: i32 = 2145;
pub const R_xmlexists_argument_1: i32 = 2146;
pub const R_xmlexists_argument_2: i32 = 2147;
pub const R_xmlexists_argument_3: i32 = 2148;
pub const R_xmlexists_argument_4: i32 = 2149;
pub const R_xml_passing_mech_1: i32 = 2150;
pub const R_xml_passing_mech_2: i32 = 2151;
pub const R_within_group_clause_1: i32 = 2152;
pub const R_within_group_clause_2: i32 = 2153;
pub const R_filter_clause_1: i32 = 2154;
pub const R_filter_clause_2: i32 = 2155;
pub const R_window_clause_1: i32 = 2156;
pub const R_window_clause_2: i32 = 2157;
pub const R_window_definition_list_1: i32 = 2158;
pub const R_window_definition_list_2: i32 = 2159;
pub const R_window_definition_1: i32 = 2160;
pub const R_over_clause_1: i32 = 2161;
pub const R_over_clause_2: i32 = 2162;
pub const R_over_clause_3: i32 = 2163;
pub const R_window_specification_1: i32 = 2164;
pub const R_opt_existing_window_name_1: i32 = 2165;
pub const R_opt_existing_window_name_2: i32 = 2166;
pub const R_opt_partition_clause_1: i32 = 2167;
pub const R_opt_partition_clause_2: i32 = 2168;
pub const R_opt_frame_clause_1: i32 = 2169;
pub const R_opt_frame_clause_2: i32 = 2170;
pub const R_opt_frame_clause_3: i32 = 2171;
pub const R_opt_frame_clause_4: i32 = 2172;
pub const R_frame_extent_1: i32 = 2173;
pub const R_frame_extent_2: i32 = 2174;
pub const R_frame_bound_1: i32 = 2175;
pub const R_frame_bound_2: i32 = 2176;
pub const R_frame_bound_3: i32 = 2177;
pub const R_frame_bound_4: i32 = 2178;
pub const R_frame_bound_5: i32 = 2179;
pub const R_opt_window_exclusion_clause_1: i32 = 2180;
pub const R_opt_window_exclusion_clause_2: i32 = 2181;
pub const R_opt_window_exclusion_clause_3: i32 = 2182;
pub const R_opt_window_exclusion_clause_4: i32 = 2183;
pub const R_opt_window_exclusion_clause_5: i32 = 2184;
pub const R_row_1: i32 = 2185;
pub const R_row_2: i32 = 2186;
pub const R_row_3: i32 = 2187;
pub const R_explicit_row_1: i32 = 2188;
pub const R_explicit_row_2: i32 = 2189;
pub const R_implicit_row_1: i32 = 2190;
pub const R_sub_type_1: i32 = 2191;
pub const R_sub_type_2: i32 = 2192;
pub const R_sub_type_3: i32 = 2193;
pub const R_all_Op_1: i32 = 2194;
pub const R_all_Op_2: i32 = 2195;
pub const R_MathOp_1: i32 = 2196;
pub const R_MathOp_2: i32 = 2197;
pub const R_MathOp_3: i32 = 2198;
pub const R_MathOp_4: i32 = 2199;
pub const R_MathOp_5: i32 = 2200;
pub const R_MathOp_6: i32 = 2201;
pub const R_MathOp_7: i32 = 2202;
pub const R_MathOp_8: i32 = 2203;
pub const R_MathOp_9: i32 = 2204;
pub const R_MathOp_10: i32 = 2205;
pub const R_MathOp_11: i32 = 2206;
pub const R_MathOp_12: i32 = 2207;
pub const R_qual_Op_1: i32 = 2208;
pub const R_qual_Op_2: i32 = 2209;
pub const R_qual_all_Op_1: i32 = 2210;
pub const R_qual_all_Op_2: i32 = 2211;
pub const R_subquery_Op_1: i32 = 2212;
pub const R_subquery_Op_2: i32 = 2213;
pub const R_subquery_Op_3: i32 = 2214;
pub const R_subquery_Op_4: i32 = 2215;
pub const R_subquery_Op_5: i32 = 2216;
pub const R_subquery_Op_6: i32 = 2217;
pub const R_expr_list_1: i32 = 2218;
pub const R_expr_list_2: i32 = 2219;
pub const R_func_arg_list_1: i32 = 2220;
pub const R_func_arg_list_2: i32 = 2221;
pub const R_func_arg_expr_1: i32 = 2222;
pub const R_func_arg_expr_2: i32 = 2223;
pub const R_func_arg_expr_3: i32 = 2224;
pub const R_func_arg_list_opt_1: i32 = 2225;
pub const R_func_arg_list_opt_2: i32 = 2226;
pub const R_type_list_1: i32 = 2227;
pub const R_type_list_2: i32 = 2228;
pub const R_array_expr_1: i32 = 2229;
pub const R_array_expr_2: i32 = 2230;
pub const R_array_expr_3: i32 = 2231;
pub const R_array_expr_list_1: i32 = 2232;
pub const R_array_expr_list_2: i32 = 2233;
pub const R_extract_list_1: i32 = 2234;
pub const R_extract_arg_1: i32 = 2235;
pub const R_extract_arg_2: i32 = 2236;
pub const R_extract_arg_3: i32 = 2237;
pub const R_extract_arg_4: i32 = 2238;
pub const R_extract_arg_5: i32 = 2239;
pub const R_extract_arg_6: i32 = 2240;
pub const R_extract_arg_7: i32 = 2241;
pub const R_extract_arg_8: i32 = 2242;
pub const R_unicode_normal_form_1: i32 = 2243;
pub const R_unicode_normal_form_2: i32 = 2244;
pub const R_unicode_normal_form_3: i32 = 2245;
pub const R_unicode_normal_form_4: i32 = 2246;
pub const R_overlay_list_1: i32 = 2247;
pub const R_overlay_list_2: i32 = 2248;
pub const R_position_list_1: i32 = 2249;
pub const R_substr_list_1: i32 = 2250;
pub const R_substr_list_2: i32 = 2251;
pub const R_substr_list_3: i32 = 2252;
pub const R_substr_list_4: i32 = 2253;
pub const R_substr_list_5: i32 = 2254;
pub const R_trim_list_1: i32 = 2255;
pub const R_trim_list_2: i32 = 2256;
pub const R_trim_list_3: i32 = 2257;
pub const R_in_expr_1: i32 = 2258;
pub const R_in_expr_2: i32 = 2259;
pub const R_case_expr_1: i32 = 2260;
pub const R_when_clause_list_1: i32 = 2261;
pub const R_when_clause_list_2: i32 = 2262;
pub const R_when_clause_1: i32 = 2263;
pub const R_case_default_1: i32 = 2264;
pub const R_case_default_2: i32 = 2265;
pub const R_case_arg_1: i32 = 2266;
pub const R_case_arg_2: i32 = 2267;
pub const R_columnref_1: i32 = 2268;
pub const R_columnref_2: i32 = 2269;
pub const R_indirection_el_1: i32 = 2270;
pub const R_indirection_el_2: i32 = 2271;
pub const R_indirection_el_3: i32 = 2272;
pub const R_indirection_el_4: i32 = 2273;
pub const R_opt_slice_bound_1: i32 = 2274;
pub const R_opt_slice_bound_2: i32 = 2275;
pub const R_indirection_1: i32 = 2276;
pub const R_indirection_2: i32 = 2277;
pub const R_opt_indirection_1: i32 = 2278;
pub const R_opt_indirection_2: i32 = 2279;
pub const R_opt_asymmetric_1: i32 = 2280;
pub const R_opt_asymmetric_2: i32 = 2281;
pub const R_json_value_expr_1: i32 = 2282;
pub const R_json_format_clause_opt_1: i32 = 2283;
pub const R_json_format_clause_opt_2: i32 = 2284;
pub const R_json_encoding_clause_opt_1: i32 = 2285;
pub const R_json_encoding_clause_opt_2: i32 = 2286;
pub const R_json_output_clause_opt_1: i32 = 2287;
pub const R_json_output_clause_opt_2: i32 = 2288;
pub const R_json_predicate_type_constraint_1: i32 = 2289;
pub const R_json_predicate_type_constraint_2: i32 = 2290;
pub const R_json_predicate_type_constraint_3: i32 = 2291;
pub const R_json_predicate_type_constraint_4: i32 = 2292;
pub const R_json_predicate_type_constraint_5: i32 = 2293;
pub const R_json_key_uniqueness_constraint_opt_1: i32 = 2294;
pub const R_json_key_uniqueness_constraint_opt_2: i32 = 2295;
pub const R_json_key_uniqueness_constraint_opt_3: i32 = 2296;
pub const R_json_key_uniqueness_constraint_opt_4: i32 = 2297;
pub const R_json_key_uniqueness_constraint_opt_5: i32 = 2298;
pub const R_json_name_and_value_list_1: i32 = 2299;
pub const R_json_name_and_value_list_2: i32 = 2300;
pub const R_json_name_and_value_1: i32 = 2301;
pub const R_json_name_and_value_2: i32 = 2302;
pub const R_json_object_constructor_null_clause_opt_1: i32 = 2303;
pub const R_json_object_constructor_null_clause_opt_2: i32 = 2304;
pub const R_json_object_constructor_null_clause_opt_3: i32 = 2305;
pub const R_json_array_constructor_null_clause_opt_1: i32 = 2306;
pub const R_json_array_constructor_null_clause_opt_2: i32 = 2307;
pub const R_json_array_constructor_null_clause_opt_3: i32 = 2308;
pub const R_json_value_expr_list_1: i32 = 2309;
pub const R_json_value_expr_list_2: i32 = 2310;
pub const R_json_aggregate_func_1: i32 = 2311;
pub const R_json_aggregate_func_2: i32 = 2312;
pub const R_json_array_aggregate_order_by_clause_opt_1: i32 = 2313;
pub const R_json_array_aggregate_order_by_clause_opt_2: i32 = 2314;
pub const R_opt_target_list_1: i32 = 2315;
pub const R_opt_target_list_2: i32 = 2316;
pub const R_target_list_1: i32 = 2317;
pub const R_target_list_2: i32 = 2318;
pub const R_target_el_1: i32 = 2319;
pub const R_target_el_2: i32 = 2320;
pub const R_target_el_3: i32 = 2321;
pub const R_target_el_4: i32 = 2322;
pub const R_qualified_name_list_1: i32 = 2323;
pub const R_qualified_name_list_2: i32 = 2324;
pub const R_qualified_name_1: i32 = 2325;
pub const R_qualified_name_2: i32 = 2326;
pub const R_name_list_1: i32 = 2327;
pub const R_name_list_2: i32 = 2328;
pub const R_name_1: i32 = 2329;
pub const R_attr_name_1: i32 = 2330;
pub const R_file_name_1: i32 = 2331;
pub const R_func_name_1: i32 = 2332;
pub const R_func_name_2: i32 = 2333;
pub const R_AexprConst_1: i32 = 2334;
pub const R_AexprConst_2: i32 = 2335;
pub const R_AexprConst_3: i32 = 2336;
pub const R_AexprConst_4: i32 = 2337;
pub const R_AexprConst_5: i32 = 2338;
pub const R_AexprConst_6: i32 = 2339;
pub const R_AexprConst_7: i32 = 2340;
pub const R_AexprConst_8: i32 = 2341;
pub const R_AexprConst_9: i32 = 2342;
pub const R_AexprConst_10: i32 = 2343;
pub const R_AexprConst_11: i32 = 2344;
pub const R_AexprConst_12: i32 = 2345;
pub const R_AexprConst_13: i32 = 2346;
pub const R_Iconst_1: i32 = 2347;
pub const R_Sconst_1: i32 = 2348;
pub const R_SignedIconst_1: i32 = 2349;
pub const R_SignedIconst_2: i32 = 2350;
pub const R_SignedIconst_3: i32 = 2351;
pub const R_RoleId_1: i32 = 2352;
pub const R_RoleSpec_1: i32 = 2353;
pub const R_RoleSpec_2: i32 = 2354;
pub const R_RoleSpec_3: i32 = 2355;
pub const R_RoleSpec_4: i32 = 2356;
pub const R_role_list_1: i32 = 2357;
pub const R_role_list_2: i32 = 2358;
pub const R_PLpgSQL_Expr_1: i32 = 2359;
pub const R_PLAssignStmt_1: i32 = 2360;
pub const R_plassign_target_1: i32 = 2361;
pub const R_plassign_target_2: i32 = 2362;
pub const R_plassign_equals_1: i32 = 2363;
pub const R_plassign_equals_2: i32 = 2364;
pub const R_ColId_1: i32 = 2365;
pub const R_ColId_2: i32 = 2366;
pub const R_ColId_3: i32 = 2367;
pub const R_type_function_name_1: i32 = 2368;
pub const R_type_function_name_2: i32 = 2369;
pub const R_type_function_name_3: i32 = 2370;
pub const R_NonReservedWord_1: i32 = 2371;
pub const R_NonReservedWord_2: i32 = 2372;
pub const R_NonReservedWord_3: i32 = 2373;
pub const R_NonReservedWord_4: i32 = 2374;
pub const R_ColLabel_1: i32 = 2375;
pub const R_ColLabel_2: i32 = 2376;
pub const R_ColLabel_3: i32 = 2377;
pub const R_ColLabel_4: i32 = 2378;
pub const R_ColLabel_5: i32 = 2379;
pub const R_BareColLabel_1: i32 = 2380;
pub const R_BareColLabel_2: i32 = 2381;
pub const R_unreserved_keyword_1: i32 = 2382;
pub const R_unreserved_keyword_2: i32 = 2383;
pub const R_unreserved_keyword_3: i32 = 2384;
pub const R_unreserved_keyword_4: i32 = 2385;
pub const R_unreserved_keyword_5: i32 = 2386;
pub const R_unreserved_keyword_6: i32 = 2387;
pub const R_unreserved_keyword_7: i32 = 2388;
pub const R_unreserved_keyword_8: i32 = 2389;
pub const R_unreserved_keyword_9: i32 = 2390;
pub const R_unreserved_keyword_10: i32 = 2391;
pub const R_unreserved_keyword_11: i32 = 2392;
pub const R_unreserved_keyword_12: i32 = 2393;
pub const R_unreserved_keyword_13: i32 = 2394;
pub const R_unreserved_keyword_14: i32 = 2395;
pub const R_unreserved_keyword_15: i32 = 2396;
pub const R_unreserved_keyword_16: i32 = 2397;
pub const R_unreserved_keyword_17: i32 = 2398;
pub const R_unreserved_keyword_18: i32 = 2399;
pub const R_unreserved_keyword_19: i32 = 2400;
pub const R_unreserved_keyword_20: i32 = 2401;
pub const R_unreserved_keyword_21: i32 = 2402;
pub const R_unreserved_keyword_22: i32 = 2403;
pub const R_unreserved_keyword_23: i32 = 2404;
pub const R_unreserved_keyword_24: i32 = 2405;
pub const R_unreserved_keyword_25: i32 = 2406;
pub const R_unreserved_keyword_26: i32 = 2407;
pub const R_unreserved_keyword_27: i32 = 2408;
pub const R_unreserved_keyword_28: i32 = 2409;
pub const R_unreserved_keyword_29: i32 = 2410;
pub const R_unreserved_keyword_30: i32 = 2411;
pub const R_unreserved_keyword_31: i32 = 2412;
pub const R_unreserved_keyword_32: i32 = 2413;
pub const R_unreserved_keyword_33: i32 = 2414;
pub const R_unreserved_keyword_34: i32 = 2415;
pub const R_unreserved_keyword_35: i32 = 2416;
pub const R_unreserved_keyword_36: i32 = 2417;
pub const R_unreserved_keyword_37: i32 = 2418;
pub const R_unreserved_keyword_38: i32 = 2419;
pub const R_unreserved_keyword_39: i32 = 2420;
pub const R_unreserved_keyword_40: i32 = 2421;
pub const R_unreserved_keyword_41: i32 = 2422;
pub const R_unreserved_keyword_42: i32 = 2423;
pub const R_unreserved_keyword_43: i32 = 2424;
pub const R_unreserved_keyword_44: i32 = 2425;
pub const R_unreserved_keyword_45: i32 = 2426;
pub const R_unreserved_keyword_46: i32 = 2427;
pub const R_unreserved_keyword_47: i32 = 2428;
pub const R_unreserved_keyword_48: i32 = 2429;
pub const R_unreserved_keyword_49: i32 = 2430;
pub const R_unreserved_keyword_50: i32 = 2431;
pub const R_unreserved_keyword_51: i32 = 2432;
pub const R_unreserved_keyword_52: i32 = 2433;
pub const R_unreserved_keyword_53: i32 = 2434;
pub const R_unreserved_keyword_54: i32 = 2435;
pub const R_unreserved_keyword_55: i32 = 2436;
pub const R_unreserved_keyword_56: i32 = 2437;
pub const R_unreserved_keyword_57: i32 = 2438;
pub const R_unreserved_keyword_58: i32 = 2439;
pub const R_unreserved_keyword_59: i32 = 2440;
pub const R_unreserved_keyword_60: i32 = 2441;
pub const R_unreserved_keyword_61: i32 = 2442;
pub const R_unreserved_keyword_62: i32 = 2443;
pub const R_unreserved_keyword_63: i32 = 2444;
pub const R_unreserved_keyword_64: i32 = 2445;
pub const R_unreserved_keyword_65: i32 = 2446;
pub const R_unreserved_keyword_66: i32 = 2447;
pub const R_unreserved_keyword_67: i32 = 2448;
pub const R_unreserved_keyword_68: i32 = 2449;
pub const R_unreserved_keyword_69: i32 = 2450;
pub const R_unreserved_keyword_70: i32 = 2451;
pub const R_unreserved_keyword_71: i32 = 2452;
pub const R_unreserved_keyword_72: i32 = 2453;
pub const R_unreserved_keyword_73: i32 = 2454;
pub const R_unreserved_keyword_74: i32 = 2455;
pub const R_unreserved_keyword_75: i32 = 2456;
pub const R_unreserved_keyword_76: i32 = 2457;
pub const R_unreserved_keyword_77: i32 = 2458;
pub const R_unreserved_keyword_78: i32 = 2459;
pub const R_unreserved_keyword_79: i32 = 2460;
pub const R_unreserved_keyword_80: i32 = 2461;
pub const R_unreserved_keyword_81: i32 = 2462;
pub const R_unreserved_keyword_82: i32 = 2463;
pub const R_unreserved_keyword_83: i32 = 2464;
pub const R_unreserved_keyword_84: i32 = 2465;
pub const R_unreserved_keyword_85: i32 = 2466;
pub const R_unreserved_keyword_86: i32 = 2467;
pub const R_unreserved_keyword_87: i32 = 2468;
pub const R_unreserved_keyword_88: i32 = 2469;
pub const R_unreserved_keyword_89: i32 = 2470;
pub const R_unreserved_keyword_90: i32 = 2471;
pub const R_unreserved_keyword_91: i32 = 2472;
pub const R_unreserved_keyword_92: i32 = 2473;
pub const R_unreserved_keyword_93: i32 = 2474;
pub const R_unreserved_keyword_94: i32 = 2475;
pub const R_unreserved_keyword_95: i32 = 2476;
pub const R_unreserved_keyword_96: i32 = 2477;
pub const R_unreserved_keyword_97: i32 = 2478;
pub const R_unreserved_keyword_98: i32 = 2479;
pub const R_unreserved_keyword_99: i32 = 2480;
pub const R_unreserved_keyword_100: i32 = 2481;
pub const R_unreserved_keyword_101: i32 = 2482;
pub const R_unreserved_keyword_102: i32 = 2483;
pub const R_unreserved_keyword_103: i32 = 2484;
pub const R_unreserved_keyword_104: i32 = 2485;
pub const R_unreserved_keyword_105: i32 = 2486;
pub const R_unreserved_keyword_106: i32 = 2487;
pub const R_unreserved_keyword_107: i32 = 2488;
pub const R_unreserved_keyword_108: i32 = 2489;
pub const R_unreserved_keyword_109: i32 = 2490;
pub const R_unreserved_keyword_110: i32 = 2491;
pub const R_unreserved_keyword_111: i32 = 2492;
pub const R_unreserved_keyword_112: i32 = 2493;
pub const R_unreserved_keyword_113: i32 = 2494;
pub const R_unreserved_keyword_114: i32 = 2495;
pub const R_unreserved_keyword_115: i32 = 2496;
pub const R_unreserved_keyword_116: i32 = 2497;
pub const R_unreserved_keyword_117: i32 = 2498;
pub const R_unreserved_keyword_118: i32 = 2499;
pub const R_unreserved_keyword_119: i32 = 2500;
pub const R_unreserved_keyword_120: i32 = 2501;
pub const R_unreserved_keyword_121: i32 = 2502;
pub const R_unreserved_keyword_122: i32 = 2503;
pub const R_unreserved_keyword_123: i32 = 2504;
pub const R_unreserved_keyword_124: i32 = 2505;
pub const R_unreserved_keyword_125: i32 = 2506;
pub const R_unreserved_keyword_126: i32 = 2507;
pub const R_unreserved_keyword_127: i32 = 2508;
pub const R_unreserved_keyword_128: i32 = 2509;
pub const R_unreserved_keyword_129: i32 = 2510;
pub const R_unreserved_keyword_130: i32 = 2511;
pub const R_unreserved_keyword_131: i32 = 2512;
pub const R_unreserved_keyword_132: i32 = 2513;
pub const R_unreserved_keyword_133: i32 = 2514;
pub const R_unreserved_keyword_134: i32 = 2515;
pub const R_unreserved_keyword_135: i32 = 2516;
pub const R_unreserved_keyword_136: i32 = 2517;
pub const R_unreserved_keyword_137: i32 = 2518;
pub const R_unreserved_keyword_138: i32 = 2519;
pub const R_unreserved_keyword_139: i32 = 2520;
pub const R_unreserved_keyword_140: i32 = 2521;
pub const R_unreserved_keyword_141: i32 = 2522;
pub const R_unreserved_keyword_142: i32 = 2523;
pub const R_unreserved_keyword_143: i32 = 2524;
pub const R_unreserved_keyword_144: i32 = 2525;
pub const R_unreserved_keyword_145: i32 = 2526;
pub const R_unreserved_keyword_146: i32 = 2527;
pub const R_unreserved_keyword_147: i32 = 2528;
pub const R_unreserved_keyword_148: i32 = 2529;
pub const R_unreserved_keyword_149: i32 = 2530;
pub const R_unreserved_keyword_150: i32 = 2531;
pub const R_unreserved_keyword_151: i32 = 2532;
pub const R_unreserved_keyword_152: i32 = 2533;
pub const R_unreserved_keyword_153: i32 = 2534;
pub const R_unreserved_keyword_154: i32 = 2535;
pub const R_unreserved_keyword_155: i32 = 2536;
pub const R_unreserved_keyword_156: i32 = 2537;
pub const R_unreserved_keyword_157: i32 = 2538;
pub const R_unreserved_keyword_158: i32 = 2539;
pub const R_unreserved_keyword_159: i32 = 2540;
pub const R_unreserved_keyword_160: i32 = 2541;
pub const R_unreserved_keyword_161: i32 = 2542;
pub const R_unreserved_keyword_162: i32 = 2543;
pub const R_unreserved_keyword_163: i32 = 2544;
pub const R_unreserved_keyword_164: i32 = 2545;
pub const R_unreserved_keyword_165: i32 = 2546;
pub const R_unreserved_keyword_166: i32 = 2547;
pub const R_unreserved_keyword_167: i32 = 2548;
pub const R_unreserved_keyword_168: i32 = 2549;
pub const R_unreserved_keyword_169: i32 = 2550;
pub const R_unreserved_keyword_170: i32 = 2551;
pub const R_unreserved_keyword_171: i32 = 2552;
pub const R_unreserved_keyword_172: i32 = 2553;
pub const R_unreserved_keyword_173: i32 = 2554;
pub const R_unreserved_keyword_174: i32 = 2555;
pub const R_unreserved_keyword_175: i32 = 2556;
pub const R_unreserved_keyword_176: i32 = 2557;
pub const R_unreserved_keyword_177: i32 = 2558;
pub const R_unreserved_keyword_178: i32 = 2559;
pub const R_unreserved_keyword_179: i32 = 2560;
pub const R_unreserved_keyword_180: i32 = 2561;
pub const R_unreserved_keyword_181: i32 = 2562;
pub const R_unreserved_keyword_182: i32 = 2563;
pub const R_unreserved_keyword_183: i32 = 2564;
pub const R_unreserved_keyword_184: i32 = 2565;
pub const R_unreserved_keyword_185: i32 = 2566;
pub const R_unreserved_keyword_186: i32 = 2567;
pub const R_unreserved_keyword_187: i32 = 2568;
pub const R_unreserved_keyword_188: i32 = 2569;
pub const R_unreserved_keyword_189: i32 = 2570;
pub const R_unreserved_keyword_190: i32 = 2571;
pub const R_unreserved_keyword_191: i32 = 2572;
pub const R_unreserved_keyword_192: i32 = 2573;
pub const R_unreserved_keyword_193: i32 = 2574;
pub const R_unreserved_keyword_194: i32 = 2575;
pub const R_unreserved_keyword_195: i32 = 2576;
pub const R_unreserved_keyword_196: i32 = 2577;
pub const R_unreserved_keyword_197: i32 = 2578;
pub const R_unreserved_keyword_198: i32 = 2579;
pub const R_unreserved_keyword_199: i32 = 2580;
pub const R_unreserved_keyword_200: i32 = 2581;
pub const R_unreserved_keyword_201: i32 = 2582;
pub const R_unreserved_keyword_202: i32 = 2583;
pub const R_unreserved_keyword_203: i32 = 2584;
pub const R_unreserved_keyword_204: i32 = 2585;
pub const R_unreserved_keyword_205: i32 = 2586;
pub const R_unreserved_keyword_206: i32 = 2587;
pub const R_unreserved_keyword_207: i32 = 2588;
pub const R_unreserved_keyword_208: i32 = 2589;
pub const R_unreserved_keyword_209: i32 = 2590;
pub const R_unreserved_keyword_210: i32 = 2591;
pub const R_unreserved_keyword_211: i32 = 2592;
pub const R_unreserved_keyword_212: i32 = 2593;
pub const R_unreserved_keyword_213: i32 = 2594;
pub const R_unreserved_keyword_214: i32 = 2595;
pub const R_unreserved_keyword_215: i32 = 2596;
pub const R_unreserved_keyword_216: i32 = 2597;
pub const R_unreserved_keyword_217: i32 = 2598;
pub const R_unreserved_keyword_218: i32 = 2599;
pub const R_unreserved_keyword_219: i32 = 2600;
pub const R_unreserved_keyword_220: i32 = 2601;
pub const R_unreserved_keyword_221: i32 = 2602;
pub const R_unreserved_keyword_222: i32 = 2603;
pub const R_unreserved_keyword_223: i32 = 2604;
pub const R_unreserved_keyword_224: i32 = 2605;
pub const R_unreserved_keyword_225: i32 = 2606;
pub const R_unreserved_keyword_226: i32 = 2607;
pub const R_unreserved_keyword_227: i32 = 2608;
pub const R_unreserved_keyword_228: i32 = 2609;
pub const R_unreserved_keyword_229: i32 = 2610;
pub const R_unreserved_keyword_230: i32 = 2611;
pub const R_unreserved_keyword_231: i32 = 2612;
pub const R_unreserved_keyword_232: i32 = 2613;
pub const R_unreserved_keyword_233: i32 = 2614;
pub const R_unreserved_keyword_234: i32 = 2615;
pub const R_unreserved_keyword_235: i32 = 2616;
pub const R_unreserved_keyword_236: i32 = 2617;
pub const R_unreserved_keyword_237: i32 = 2618;
pub const R_unreserved_keyword_238: i32 = 2619;
pub const R_unreserved_keyword_239: i32 = 2620;
pub const R_unreserved_keyword_240: i32 = 2621;
pub const R_unreserved_keyword_241: i32 = 2622;
pub const R_unreserved_keyword_242: i32 = 2623;
pub const R_unreserved_keyword_243: i32 = 2624;
pub const R_unreserved_keyword_244: i32 = 2625;
pub const R_unreserved_keyword_245: i32 = 2626;
pub const R_unreserved_keyword_246: i32 = 2627;
pub const R_unreserved_keyword_247: i32 = 2628;
pub const R_unreserved_keyword_248: i32 = 2629;
pub const R_unreserved_keyword_249: i32 = 2630;
pub const R_unreserved_keyword_250: i32 = 2631;
pub const R_unreserved_keyword_251: i32 = 2632;
pub const R_unreserved_keyword_252: i32 = 2633;
pub const R_unreserved_keyword_253: i32 = 2634;
pub const R_unreserved_keyword_254: i32 = 2635;
pub const R_unreserved_keyword_255: i32 = 2636;
pub const R_unreserved_keyword_256: i32 = 2637;
pub const R_unreserved_keyword_257: i32 = 2638;
pub const R_unreserved_keyword_258: i32 = 2639;
pub const R_unreserved_keyword_259: i32 = 2640;
pub const R_unreserved_keyword_260: i32 = 2641;
pub const R_unreserved_keyword_261: i32 = 2642;
pub const R_unreserved_keyword_262: i32 = 2643;
pub const R_unreserved_keyword_263: i32 = 2644;
pub const R_unreserved_keyword_264: i32 = 2645;
pub const R_unreserved_keyword_265: i32 = 2646;
pub const R_unreserved_keyword_266: i32 = 2647;
pub const R_unreserved_keyword_267: i32 = 2648;
pub const R_unreserved_keyword_268: i32 = 2649;
pub const R_unreserved_keyword_269: i32 = 2650;
pub const R_unreserved_keyword_270: i32 = 2651;
pub const R_unreserved_keyword_271: i32 = 2652;
pub const R_unreserved_keyword_272: i32 = 2653;
pub const R_unreserved_keyword_273: i32 = 2654;
pub const R_unreserved_keyword_274: i32 = 2655;
pub const R_unreserved_keyword_275: i32 = 2656;
pub const R_unreserved_keyword_276: i32 = 2657;
pub const R_unreserved_keyword_277: i32 = 2658;
pub const R_unreserved_keyword_278: i32 = 2659;
pub const R_unreserved_keyword_279: i32 = 2660;
pub const R_unreserved_keyword_280: i32 = 2661;
pub const R_unreserved_keyword_281: i32 = 2662;
pub const R_unreserved_keyword_282: i32 = 2663;
pub const R_unreserved_keyword_283: i32 = 2664;
pub const R_unreserved_keyword_284: i32 = 2665;
pub const R_unreserved_keyword_285: i32 = 2666;
pub const R_unreserved_keyword_286: i32 = 2667;
pub const R_unreserved_keyword_287: i32 = 2668;
pub const R_unreserved_keyword_288: i32 = 2669;
pub const R_unreserved_keyword_289: i32 = 2670;
pub const R_unreserved_keyword_290: i32 = 2671;
pub const R_unreserved_keyword_291: i32 = 2672;
pub const R_unreserved_keyword_292: i32 = 2673;
pub const R_unreserved_keyword_293: i32 = 2674;
pub const R_unreserved_keyword_294: i32 = 2675;
pub const R_unreserved_keyword_295: i32 = 2676;
pub const R_unreserved_keyword_296: i32 = 2677;
pub const R_unreserved_keyword_297: i32 = 2678;
pub const R_unreserved_keyword_298: i32 = 2679;
pub const R_unreserved_keyword_299: i32 = 2680;
pub const R_unreserved_keyword_300: i32 = 2681;
pub const R_unreserved_keyword_301: i32 = 2682;
pub const R_unreserved_keyword_302: i32 = 2683;
pub const R_unreserved_keyword_303: i32 = 2684;
pub const R_unreserved_keyword_304: i32 = 2685;
pub const R_unreserved_keyword_305: i32 = 2686;
pub const R_unreserved_keyword_306: i32 = 2687;
pub const R_unreserved_keyword_307: i32 = 2688;
pub const R_unreserved_keyword_308: i32 = 2689;
pub const R_unreserved_keyword_309: i32 = 2690;
pub const R_unreserved_keyword_310: i32 = 2691;
pub const R_unreserved_keyword_311: i32 = 2692;
pub const R_unreserved_keyword_312: i32 = 2693;
pub const R_unreserved_keyword_313: i32 = 2694;
pub const R_unreserved_keyword_314: i32 = 2695;
pub const R_unreserved_keyword_315: i32 = 2696;
pub const R_col_name_keyword_1: i32 = 2697;
pub const R_col_name_keyword_2: i32 = 2698;
pub const R_col_name_keyword_3: i32 = 2699;
pub const R_col_name_keyword_4: i32 = 2700;
pub const R_col_name_keyword_5: i32 = 2701;
pub const R_col_name_keyword_6: i32 = 2702;
pub const R_col_name_keyword_7: i32 = 2703;
pub const R_col_name_keyword_8: i32 = 2704;
pub const R_col_name_keyword_9: i32 = 2705;
pub const R_col_name_keyword_10: i32 = 2706;
pub const R_col_name_keyword_11: i32 = 2707;
pub const R_col_name_keyword_12: i32 = 2708;
pub const R_col_name_keyword_13: i32 = 2709;
pub const R_col_name_keyword_14: i32 = 2710;
pub const R_col_name_keyword_15: i32 = 2711;
pub const R_col_name_keyword_16: i32 = 2712;
pub const R_col_name_keyword_17: i32 = 2713;
pub const R_col_name_keyword_18: i32 = 2714;
pub const R_col_name_keyword_19: i32 = 2715;
pub const R_col_name_keyword_20: i32 = 2716;
pub const R_col_name_keyword_21: i32 = 2717;
pub const R_col_name_keyword_22: i32 = 2718;
pub const R_col_name_keyword_23: i32 = 2719;
pub const R_col_name_keyword_24: i32 = 2720;
pub const R_col_name_keyword_25: i32 = 2721;
pub const R_col_name_keyword_26: i32 = 2722;
pub const R_col_name_keyword_27: i32 = 2723;
pub const R_col_name_keyword_28: i32 = 2724;
pub const R_col_name_keyword_29: i32 = 2725;
pub const R_col_name_keyword_30: i32 = 2726;
pub const R_col_name_keyword_31: i32 = 2727;
pub const R_col_name_keyword_32: i32 = 2728;
pub const R_col_name_keyword_33: i32 = 2729;
pub const R_col_name_keyword_34: i32 = 2730;
pub const R_col_name_keyword_35: i32 = 2731;
pub const R_col_name_keyword_36: i32 = 2732;
pub const R_col_name_keyword_37: i32 = 2733;
pub const R_col_name_keyword_38: i32 = 2734;
pub const R_col_name_keyword_39: i32 = 2735;
pub const R_col_name_keyword_40: i32 = 2736;
pub const R_col_name_keyword_41: i32 = 2737;
pub const R_col_name_keyword_42: i32 = 2738;
pub const R_col_name_keyword_43: i32 = 2739;
pub const R_col_name_keyword_44: i32 = 2740;
pub const R_col_name_keyword_45: i32 = 2741;
pub const R_col_name_keyword_46: i32 = 2742;
pub const R_col_name_keyword_47: i32 = 2743;
pub const R_col_name_keyword_48: i32 = 2744;
pub const R_col_name_keyword_49: i32 = 2745;
pub const R_col_name_keyword_50: i32 = 2746;
pub const R_col_name_keyword_51: i32 = 2747;
pub const R_col_name_keyword_52: i32 = 2748;
pub const R_col_name_keyword_53: i32 = 2749;
pub const R_col_name_keyword_54: i32 = 2750;
pub const R_col_name_keyword_55: i32 = 2751;
pub const R_type_func_name_keyword_1: i32 = 2752;
pub const R_type_func_name_keyword_2: i32 = 2753;
pub const R_type_func_name_keyword_3: i32 = 2754;
pub const R_type_func_name_keyword_4: i32 = 2755;
pub const R_type_func_name_keyword_5: i32 = 2756;
pub const R_type_func_name_keyword_6: i32 = 2757;
pub const R_type_func_name_keyword_7: i32 = 2758;
pub const R_type_func_name_keyword_8: i32 = 2759;
pub const R_type_func_name_keyword_9: i32 = 2760;
pub const R_type_func_name_keyword_10: i32 = 2761;
pub const R_type_func_name_keyword_11: i32 = 2762;
pub const R_type_func_name_keyword_12: i32 = 2763;
pub const R_type_func_name_keyword_13: i32 = 2764;
pub const R_type_func_name_keyword_14: i32 = 2765;
pub const R_type_func_name_keyword_15: i32 = 2766;
pub const R_type_func_name_keyword_16: i32 = 2767;
pub const R_type_func_name_keyword_17: i32 = 2768;
pub const R_type_func_name_keyword_18: i32 = 2769;
pub const R_type_func_name_keyword_19: i32 = 2770;
pub const R_type_func_name_keyword_20: i32 = 2771;
pub const R_type_func_name_keyword_21: i32 = 2772;
pub const R_type_func_name_keyword_22: i32 = 2773;
pub const R_type_func_name_keyword_23: i32 = 2774;
pub const R_reserved_keyword_1: i32 = 2775;
pub const R_reserved_keyword_2: i32 = 2776;
pub const R_reserved_keyword_3: i32 = 2777;
pub const R_reserved_keyword_4: i32 = 2778;
pub const R_reserved_keyword_5: i32 = 2779;
pub const R_reserved_keyword_6: i32 = 2780;
pub const R_reserved_keyword_7: i32 = 2781;
pub const R_reserved_keyword_8: i32 = 2782;
pub const R_reserved_keyword_9: i32 = 2783;
pub const R_reserved_keyword_10: i32 = 2784;
pub const R_reserved_keyword_11: i32 = 2785;
pub const R_reserved_keyword_12: i32 = 2786;
pub const R_reserved_keyword_13: i32 = 2787;
pub const R_reserved_keyword_14: i32 = 2788;
pub const R_reserved_keyword_15: i32 = 2789;
pub const R_reserved_keyword_16: i32 = 2790;
pub const R_reserved_keyword_17: i32 = 2791;
pub const R_reserved_keyword_18: i32 = 2792;
pub const R_reserved_keyword_19: i32 = 2793;
pub const R_reserved_keyword_20: i32 = 2794;
pub const R_reserved_keyword_21: i32 = 2795;
pub const R_reserved_keyword_22: i32 = 2796;
pub const R_reserved_keyword_23: i32 = 2797;
pub const R_reserved_keyword_24: i32 = 2798;
pub const R_reserved_keyword_25: i32 = 2799;
pub const R_reserved_keyword_26: i32 = 2800;
pub const R_reserved_keyword_27: i32 = 2801;
pub const R_reserved_keyword_28: i32 = 2802;
pub const R_reserved_keyword_29: i32 = 2803;
pub const R_reserved_keyword_30: i32 = 2804;
pub const R_reserved_keyword_31: i32 = 2805;
pub const R_reserved_keyword_32: i32 = 2806;
pub const R_reserved_keyword_33: i32 = 2807;
pub const R_reserved_keyword_34: i32 = 2808;
pub const R_reserved_keyword_35: i32 = 2809;
pub const R_reserved_keyword_36: i32 = 2810;
pub const R_reserved_keyword_37: i32 = 2811;
pub const R_reserved_keyword_38: i32 = 2812;
pub const R_reserved_keyword_39: i32 = 2813;
pub const R_reserved_keyword_40: i32 = 2814;
pub const R_reserved_keyword_41: i32 = 2815;
pub const R_reserved_keyword_42: i32 = 2816;
pub const R_reserved_keyword_43: i32 = 2817;
pub const R_reserved_keyword_44: i32 = 2818;
pub const R_reserved_keyword_45: i32 = 2819;
pub const R_reserved_keyword_46: i32 = 2820;
pub const R_reserved_keyword_47: i32 = 2821;
pub const R_reserved_keyword_48: i32 = 2822;
pub const R_reserved_keyword_49: i32 = 2823;
pub const R_reserved_keyword_50: i32 = 2824;
pub const R_reserved_keyword_51: i32 = 2825;
pub const R_reserved_keyword_52: i32 = 2826;
pub const R_reserved_keyword_53: i32 = 2827;
pub const R_reserved_keyword_54: i32 = 2828;
pub const R_reserved_keyword_55: i32 = 2829;
pub const R_reserved_keyword_56: i32 = 2830;
pub const R_reserved_keyword_57: i32 = 2831;
pub const R_reserved_keyword_58: i32 = 2832;
pub const R_reserved_keyword_59: i32 = 2833;
pub const R_reserved_keyword_60: i32 = 2834;
pub const R_reserved_keyword_61: i32 = 2835;
pub const R_reserved_keyword_62: i32 = 2836;
pub const R_reserved_keyword_63: i32 = 2837;
pub const R_reserved_keyword_64: i32 = 2838;
pub const R_reserved_keyword_65: i32 = 2839;
pub const R_reserved_keyword_66: i32 = 2840;
pub const R_reserved_keyword_67: i32 = 2841;
pub const R_reserved_keyword_68: i32 = 2842;
pub const R_reserved_keyword_69: i32 = 2843;
pub const R_reserved_keyword_70: i32 = 2844;
pub const R_reserved_keyword_71: i32 = 2845;
pub const R_reserved_keyword_72: i32 = 2846;
pub const R_reserved_keyword_73: i32 = 2847;
pub const R_reserved_keyword_74: i32 = 2848;
pub const R_reserved_keyword_75: i32 = 2849;
pub const R_reserved_keyword_76: i32 = 2850;
pub const R_reserved_keyword_77: i32 = 2851;
pub const R_reserved_keyword_78: i32 = 2852;
pub const R_bare_label_keyword_1: i32 = 2853;
pub const R_bare_label_keyword_2: i32 = 2854;
pub const R_bare_label_keyword_3: i32 = 2855;
pub const R_bare_label_keyword_4: i32 = 2856;
pub const R_bare_label_keyword_5: i32 = 2857;
pub const R_bare_label_keyword_6: i32 = 2858;
pub const R_bare_label_keyword_7: i32 = 2859;
pub const R_bare_label_keyword_8: i32 = 2860;
pub const R_bare_label_keyword_9: i32 = 2861;
pub const R_bare_label_keyword_10: i32 = 2862;
pub const R_bare_label_keyword_11: i32 = 2863;
pub const R_bare_label_keyword_12: i32 = 2864;
pub const R_bare_label_keyword_13: i32 = 2865;
pub const R_bare_label_keyword_14: i32 = 2866;
pub const R_bare_label_keyword_15: i32 = 2867;
pub const R_bare_label_keyword_16: i32 = 2868;
pub const R_bare_label_keyword_17: i32 = 2869;
pub const R_bare_label_keyword_18: i32 = 2870;
pub const R_bare_label_keyword_19: i32 = 2871;
pub const R_bare_label_keyword_20: i32 = 2872;
pub const R_bare_label_keyword_21: i32 = 2873;
pub const R_bare_label_keyword_22: i32 = 2874;
pub const R_bare_label_keyword_23: i32 = 2875;
pub const R_bare_label_keyword_24: i32 = 2876;
pub const R_bare_label_keyword_25: i32 = 2877;
pub const R_bare_label_keyword_26: i32 = 2878;
pub const R_bare_label_keyword_27: i32 = 2879;
pub const R_bare_label_keyword_28: i32 = 2880;
pub const R_bare_label_keyword_29: i32 = 2881;
pub const R_bare_label_keyword_30: i32 = 2882;
pub const R_bare_label_keyword_31: i32 = 2883;
pub const R_bare_label_keyword_32: i32 = 2884;
pub const R_bare_label_keyword_33: i32 = 2885;
pub const R_bare_label_keyword_34: i32 = 2886;
pub const R_bare_label_keyword_35: i32 = 2887;
pub const R_bare_label_keyword_36: i32 = 2888;
pub const R_bare_label_keyword_37: i32 = 2889;
pub const R_bare_label_keyword_38: i32 = 2890;
pub const R_bare_label_keyword_39: i32 = 2891;
pub const R_bare_label_keyword_40: i32 = 2892;
pub const R_bare_label_keyword_41: i32 = 2893;
pub const R_bare_label_keyword_42: i32 = 2894;
pub const R_bare_label_keyword_43: i32 = 2895;
pub const R_bare_label_keyword_44: i32 = 2896;
pub const R_bare_label_keyword_45: i32 = 2897;
pub const R_bare_label_keyword_46: i32 = 2898;
pub const R_bare_label_keyword_47: i32 = 2899;
pub const R_bare_label_keyword_48: i32 = 2900;
pub const R_bare_label_keyword_49: i32 = 2901;
pub const R_bare_label_keyword_50: i32 = 2902;
pub const R_bare_label_keyword_51: i32 = 2903;
pub const R_bare_label_keyword_52: i32 = 2904;
pub const R_bare_label_keyword_53: i32 = 2905;
pub const R_bare_label_keyword_54: i32 = 2906;
pub const R_bare_label_keyword_55: i32 = 2907;
pub const R_bare_label_keyword_56: i32 = 2908;
pub const R_bare_label_keyword_57: i32 = 2909;
pub const R_bare_label_keyword_58: i32 = 2910;
pub const R_bare_label_keyword_59: i32 = 2911;
pub const R_bare_label_keyword_60: i32 = 2912;
pub const R_bare_label_keyword_61: i32 = 2913;
pub const R_bare_label_keyword_62: i32 = 2914;
pub const R_bare_label_keyword_63: i32 = 2915;
pub const R_bare_label_keyword_64: i32 = 2916;
pub const R_bare_label_keyword_65: i32 = 2917;
pub const R_bare_label_keyword_66: i32 = 2918;
pub const R_bare_label_keyword_67: i32 = 2919;
pub const R_bare_label_keyword_68: i32 = 2920;
pub const R_bare_label_keyword_69: i32 = 2921;
pub const R_bare_label_keyword_70: i32 = 2922;
pub const R_bare_label_keyword_71: i32 = 2923;
pub const R_bare_label_keyword_72: i32 = 2924;
pub const R_bare_label_keyword_73: i32 = 2925;
pub const R_bare_label_keyword_74: i32 = 2926;
pub const R_bare_label_keyword_75: i32 = 2927;
pub const R_bare_label_keyword_76: i32 = 2928;
pub const R_bare_label_keyword_77: i32 = 2929;
pub const R_bare_label_keyword_78: i32 = 2930;
pub const R_bare_label_keyword_79: i32 = 2931;
pub const R_bare_label_keyword_80: i32 = 2932;
pub const R_bare_label_keyword_81: i32 = 2933;
pub const R_bare_label_keyword_82: i32 = 2934;
pub const R_bare_label_keyword_83: i32 = 2935;
pub const R_bare_label_keyword_84: i32 = 2936;
pub const R_bare_label_keyword_85: i32 = 2937;
pub const R_bare_label_keyword_86: i32 = 2938;
pub const R_bare_label_keyword_87: i32 = 2939;
pub const R_bare_label_keyword_88: i32 = 2940;
pub const R_bare_label_keyword_89: i32 = 2941;
pub const R_bare_label_keyword_90: i32 = 2942;
pub const R_bare_label_keyword_91: i32 = 2943;
pub const R_bare_label_keyword_92: i32 = 2944;
pub const R_bare_label_keyword_93: i32 = 2945;
pub const R_bare_label_keyword_94: i32 = 2946;
pub const R_bare_label_keyword_95: i32 = 2947;
pub const R_bare_label_keyword_96: i32 = 2948;
pub const R_bare_label_keyword_97: i32 = 2949;
pub const R_bare_label_keyword_98: i32 = 2950;
pub const R_bare_label_keyword_99: i32 = 2951;
pub const R_bare_label_keyword_100: i32 = 2952;
pub const R_bare_label_keyword_101: i32 = 2953;
pub const R_bare_label_keyword_102: i32 = 2954;
pub const R_bare_label_keyword_103: i32 = 2955;
pub const R_bare_label_keyword_104: i32 = 2956;
pub const R_bare_label_keyword_105: i32 = 2957;
pub const R_bare_label_keyword_106: i32 = 2958;
pub const R_bare_label_keyword_107: i32 = 2959;
pub const R_bare_label_keyword_108: i32 = 2960;
pub const R_bare_label_keyword_109: i32 = 2961;
pub const R_bare_label_keyword_110: i32 = 2962;
pub const R_bare_label_keyword_111: i32 = 2963;
pub const R_bare_label_keyword_112: i32 = 2964;
pub const R_bare_label_keyword_113: i32 = 2965;
pub const R_bare_label_keyword_114: i32 = 2966;
pub const R_bare_label_keyword_115: i32 = 2967;
pub const R_bare_label_keyword_116: i32 = 2968;
pub const R_bare_label_keyword_117: i32 = 2969;
pub const R_bare_label_keyword_118: i32 = 2970;
pub const R_bare_label_keyword_119: i32 = 2971;
pub const R_bare_label_keyword_120: i32 = 2972;
pub const R_bare_label_keyword_121: i32 = 2973;
pub const R_bare_label_keyword_122: i32 = 2974;
pub const R_bare_label_keyword_123: i32 = 2975;
pub const R_bare_label_keyword_124: i32 = 2976;
pub const R_bare_label_keyword_125: i32 = 2977;
pub const R_bare_label_keyword_126: i32 = 2978;
pub const R_bare_label_keyword_127: i32 = 2979;
pub const R_bare_label_keyword_128: i32 = 2980;
pub const R_bare_label_keyword_129: i32 = 2981;
pub const R_bare_label_keyword_130: i32 = 2982;
pub const R_bare_label_keyword_131: i32 = 2983;
pub const R_bare_label_keyword_132: i32 = 2984;
pub const R_bare_label_keyword_133: i32 = 2985;
pub const R_bare_label_keyword_134: i32 = 2986;
pub const R_bare_label_keyword_135: i32 = 2987;
pub const R_bare_label_keyword_136: i32 = 2988;
pub const R_bare_label_keyword_137: i32 = 2989;
pub const R_bare_label_keyword_138: i32 = 2990;
pub const R_bare_label_keyword_139: i32 = 2991;
pub const R_bare_label_keyword_140: i32 = 2992;
pub const R_bare_label_keyword_141: i32 = 2993;
pub const R_bare_label_keyword_142: i32 = 2994;
pub const R_bare_label_keyword_143: i32 = 2995;
pub const R_bare_label_keyword_144: i32 = 2996;
pub const R_bare_label_keyword_145: i32 = 2997;
pub const R_bare_label_keyword_146: i32 = 2998;
pub const R_bare_label_keyword_147: i32 = 2999;
pub const R_bare_label_keyword_148: i32 = 3000;
pub const R_bare_label_keyword_149: i32 = 3001;
pub const R_bare_label_keyword_150: i32 = 3002;
pub const R_bare_label_keyword_151: i32 = 3003;
pub const R_bare_label_keyword_152: i32 = 3004;
pub const R_bare_label_keyword_153: i32 = 3005;
pub const R_bare_label_keyword_154: i32 = 3006;
pub const R_bare_label_keyword_155: i32 = 3007;
pub const R_bare_label_keyword_156: i32 = 3008;
pub const R_bare_label_keyword_157: i32 = 3009;
pub const R_bare_label_keyword_158: i32 = 3010;
pub const R_bare_label_keyword_159: i32 = 3011;
pub const R_bare_label_keyword_160: i32 = 3012;
pub const R_bare_label_keyword_161: i32 = 3013;
pub const R_bare_label_keyword_162: i32 = 3014;
pub const R_bare_label_keyword_163: i32 = 3015;
pub const R_bare_label_keyword_164: i32 = 3016;
pub const R_bare_label_keyword_165: i32 = 3017;
pub const R_bare_label_keyword_166: i32 = 3018;
pub const R_bare_label_keyword_167: i32 = 3019;
pub const R_bare_label_keyword_168: i32 = 3020;
pub const R_bare_label_keyword_169: i32 = 3021;
pub const R_bare_label_keyword_170: i32 = 3022;
pub const R_bare_label_keyword_171: i32 = 3023;
pub const R_bare_label_keyword_172: i32 = 3024;
pub const R_bare_label_keyword_173: i32 = 3025;
pub const R_bare_label_keyword_174: i32 = 3026;
pub const R_bare_label_keyword_175: i32 = 3027;
pub const R_bare_label_keyword_176: i32 = 3028;
pub const R_bare_label_keyword_177: i32 = 3029;
pub const R_bare_label_keyword_178: i32 = 3030;
pub const R_bare_label_keyword_179: i32 = 3031;
pub const R_bare_label_keyword_180: i32 = 3032;
pub const R_bare_label_keyword_181: i32 = 3033;
pub const R_bare_label_keyword_182: i32 = 3034;
pub const R_bare_label_keyword_183: i32 = 3035;
pub const R_bare_label_keyword_184: i32 = 3036;
pub const R_bare_label_keyword_185: i32 = 3037;
pub const R_bare_label_keyword_186: i32 = 3038;
pub const R_bare_label_keyword_187: i32 = 3039;
pub const R_bare_label_keyword_188: i32 = 3040;
pub const R_bare_label_keyword_189: i32 = 3041;
pub const R_bare_label_keyword_190: i32 = 3042;
pub const R_bare_label_keyword_191: i32 = 3043;
pub const R_bare_label_keyword_192: i32 = 3044;
pub const R_bare_label_keyword_193: i32 = 3045;
pub const R_bare_label_keyword_194: i32 = 3046;
pub const R_bare_label_keyword_195: i32 = 3047;
pub const R_bare_label_keyword_196: i32 = 3048;
pub const R_bare_label_keyword_197: i32 = 3049;
pub const R_bare_label_keyword_198: i32 = 3050;
pub const R_bare_label_keyword_199: i32 = 3051;
pub const R_bare_label_keyword_200: i32 = 3052;
pub const R_bare_label_keyword_201: i32 = 3053;
pub const R_bare_label_keyword_202: i32 = 3054;
pub const R_bare_label_keyword_203: i32 = 3055;
pub const R_bare_label_keyword_204: i32 = 3056;
pub const R_bare_label_keyword_205: i32 = 3057;
pub const R_bare_label_keyword_206: i32 = 3058;
pub const R_bare_label_keyword_207: i32 = 3059;
pub const R_bare_label_keyword_208: i32 = 3060;
pub const R_bare_label_keyword_209: i32 = 3061;
pub const R_bare_label_keyword_210: i32 = 3062;
pub const R_bare_label_keyword_211: i32 = 3063;
pub const R_bare_label_keyword_212: i32 = 3064;
pub const R_bare_label_keyword_213: i32 = 3065;
pub const R_bare_label_keyword_214: i32 = 3066;
pub const R_bare_label_keyword_215: i32 = 3067;
pub const R_bare_label_keyword_216: i32 = 3068;
pub const R_bare_label_keyword_217: i32 = 3069;
pub const R_bare_label_keyword_218: i32 = 3070;
pub const R_bare_label_keyword_219: i32 = 3071;
pub const R_bare_label_keyword_220: i32 = 3072;
pub const R_bare_label_keyword_221: i32 = 3073;
pub const R_bare_label_keyword_222: i32 = 3074;
pub const R_bare_label_keyword_223: i32 = 3075;
pub const R_bare_label_keyword_224: i32 = 3076;
pub const R_bare_label_keyword_225: i32 = 3077;
pub const R_bare_label_keyword_226: i32 = 3078;
pub const R_bare_label_keyword_227: i32 = 3079;
pub const R_bare_label_keyword_228: i32 = 3080;
pub const R_bare_label_keyword_229: i32 = 3081;
pub const R_bare_label_keyword_230: i32 = 3082;
pub const R_bare_label_keyword_231: i32 = 3083;
pub const R_bare_label_keyword_232: i32 = 3084;
pub const R_bare_label_keyword_233: i32 = 3085;
pub const R_bare_label_keyword_234: i32 = 3086;
pub const R_bare_label_keyword_235: i32 = 3087;
pub const R_bare_label_keyword_236: i32 = 3088;
pub const R_bare_label_keyword_237: i32 = 3089;
pub const R_bare_label_keyword_238: i32 = 3090;
pub const R_bare_label_keyword_239: i32 = 3091;
pub const R_bare_label_keyword_240: i32 = 3092;
pub const R_bare_label_keyword_241: i32 = 3093;
pub const R_bare_label_keyword_242: i32 = 3094;
pub const R_bare_label_keyword_243: i32 = 3095;
pub const R_bare_label_keyword_244: i32 = 3096;
pub const R_bare_label_keyword_245: i32 = 3097;
pub const R_bare_label_keyword_246: i32 = 3098;
pub const R_bare_label_keyword_247: i32 = 3099;
pub const R_bare_label_keyword_248: i32 = 3100;
pub const R_bare_label_keyword_249: i32 = 3101;
pub const R_bare_label_keyword_250: i32 = 3102;
pub const R_bare_label_keyword_251: i32 = 3103;
pub const R_bare_label_keyword_252: i32 = 3104;
pub const R_bare_label_keyword_253: i32 = 3105;
pub const R_bare_label_keyword_254: i32 = 3106;
pub const R_bare_label_keyword_255: i32 = 3107;
pub const R_bare_label_keyword_256: i32 = 3108;
pub const R_bare_label_keyword_257: i32 = 3109;
pub const R_bare_label_keyword_258: i32 = 3110;
pub const R_bare_label_keyword_259: i32 = 3111;
pub const R_bare_label_keyword_260: i32 = 3112;
pub const R_bare_label_keyword_261: i32 = 3113;
pub const R_bare_label_keyword_262: i32 = 3114;
pub const R_bare_label_keyword_263: i32 = 3115;
pub const R_bare_label_keyword_264: i32 = 3116;
pub const R_bare_label_keyword_265: i32 = 3117;
pub const R_bare_label_keyword_266: i32 = 3118;
pub const R_bare_label_keyword_267: i32 = 3119;
pub const R_bare_label_keyword_268: i32 = 3120;
pub const R_bare_label_keyword_269: i32 = 3121;
pub const R_bare_label_keyword_270: i32 = 3122;
pub const R_bare_label_keyword_271: i32 = 3123;
pub const R_bare_label_keyword_272: i32 = 3124;
pub const R_bare_label_keyword_273: i32 = 3125;
pub const R_bare_label_keyword_274: i32 = 3126;
pub const R_bare_label_keyword_275: i32 = 3127;
pub const R_bare_label_keyword_276: i32 = 3128;
pub const R_bare_label_keyword_277: i32 = 3129;
pub const R_bare_label_keyword_278: i32 = 3130;
pub const R_bare_label_keyword_279: i32 = 3131;
pub const R_bare_label_keyword_280: i32 = 3132;
pub const R_bare_label_keyword_281: i32 = 3133;
pub const R_bare_label_keyword_282: i32 = 3134;
pub const R_bare_label_keyword_283: i32 = 3135;
pub const R_bare_label_keyword_284: i32 = 3136;
pub const R_bare_label_keyword_285: i32 = 3137;
pub const R_bare_label_keyword_286: i32 = 3138;
pub const R_bare_label_keyword_287: i32 = 3139;
pub const R_bare_label_keyword_288: i32 = 3140;
pub const R_bare_label_keyword_289: i32 = 3141;
pub const R_bare_label_keyword_290: i32 = 3142;
pub const R_bare_label_keyword_291: i32 = 3143;
pub const R_bare_label_keyword_292: i32 = 3144;
pub const R_bare_label_keyword_293: i32 = 3145;
pub const R_bare_label_keyword_294: i32 = 3146;
pub const R_bare_label_keyword_295: i32 = 3147;
pub const R_bare_label_keyword_296: i32 = 3148;
pub const R_bare_label_keyword_297: i32 = 3149;
pub const R_bare_label_keyword_298: i32 = 3150;
pub const R_bare_label_keyword_299: i32 = 3151;
pub const R_bare_label_keyword_300: i32 = 3152;
pub const R_bare_label_keyword_301: i32 = 3153;
pub const R_bare_label_keyword_302: i32 = 3154;
pub const R_bare_label_keyword_303: i32 = 3155;
pub const R_bare_label_keyword_304: i32 = 3156;
pub const R_bare_label_keyword_305: i32 = 3157;
pub const R_bare_label_keyword_306: i32 = 3158;
pub const R_bare_label_keyword_307: i32 = 3159;
pub const R_bare_label_keyword_308: i32 = 3160;
pub const R_bare_label_keyword_309: i32 = 3161;
pub const R_bare_label_keyword_310: i32 = 3162;
pub const R_bare_label_keyword_311: i32 = 3163;
pub const R_bare_label_keyword_312: i32 = 3164;
pub const R_bare_label_keyword_313: i32 = 3165;
pub const R_bare_label_keyword_314: i32 = 3166;
pub const R_bare_label_keyword_315: i32 = 3167;
pub const R_bare_label_keyword_316: i32 = 3168;
pub const R_bare_label_keyword_317: i32 = 3169;
pub const R_bare_label_keyword_318: i32 = 3170;
pub const R_bare_label_keyword_319: i32 = 3171;
pub const R_bare_label_keyword_320: i32 = 3172;
pub const R_bare_label_keyword_321: i32 = 3173;
pub const R_bare_label_keyword_322: i32 = 3174;
pub const R_bare_label_keyword_323: i32 = 3175;
pub const R_bare_label_keyword_324: i32 = 3176;
pub const R_bare_label_keyword_325: i32 = 3177;
pub const R_bare_label_keyword_326: i32 = 3178;
pub const R_bare_label_keyword_327: i32 = 3179;
pub const R_bare_label_keyword_328: i32 = 3180;
pub const R_bare_label_keyword_329: i32 = 3181;
pub const R_bare_label_keyword_330: i32 = 3182;
pub const R_bare_label_keyword_331: i32 = 3183;
pub const R_bare_label_keyword_332: i32 = 3184;
pub const R_bare_label_keyword_333: i32 = 3185;
pub const R_bare_label_keyword_334: i32 = 3186;
pub const R_bare_label_keyword_335: i32 = 3187;
pub const R_bare_label_keyword_336: i32 = 3188;
pub const R_bare_label_keyword_337: i32 = 3189;
pub const R_bare_label_keyword_338: i32 = 3190;
pub const R_bare_label_keyword_339: i32 = 3191;
pub const R_bare_label_keyword_340: i32 = 3192;
pub const R_bare_label_keyword_341: i32 = 3193;
pub const R_bare_label_keyword_342: i32 = 3194;
pub const R_bare_label_keyword_343: i32 = 3195;
pub const R_bare_label_keyword_344: i32 = 3196;
pub const R_bare_label_keyword_345: i32 = 3197;
pub const R_bare_label_keyword_346: i32 = 3198;
pub const R_bare_label_keyword_347: i32 = 3199;
pub const R_bare_label_keyword_348: i32 = 3200;
pub const R_bare_label_keyword_349: i32 = 3201;
pub const R_bare_label_keyword_350: i32 = 3202;
pub const R_bare_label_keyword_351: i32 = 3203;
pub const R_bare_label_keyword_352: i32 = 3204;
pub const R_bare_label_keyword_353: i32 = 3205;
pub const R_bare_label_keyword_354: i32 = 3206;
pub const R_bare_label_keyword_355: i32 = 3207;
pub const R_bare_label_keyword_356: i32 = 3208;
pub const R_bare_label_keyword_357: i32 = 3209;
pub const R_bare_label_keyword_358: i32 = 3210;
pub const R_bare_label_keyword_359: i32 = 3211;
pub const R_bare_label_keyword_360: i32 = 3212;
pub const R_bare_label_keyword_361: i32 = 3213;
pub const R_bare_label_keyword_362: i32 = 3214;
pub const R_bare_label_keyword_363: i32 = 3215;
pub const R_bare_label_keyword_364: i32 = 3216;
pub const R_bare_label_keyword_365: i32 = 3217;
pub const R_bare_label_keyword_366: i32 = 3218;
pub const R_bare_label_keyword_367: i32 = 3219;
pub const R_bare_label_keyword_368: i32 = 3220;
pub const R_bare_label_keyword_369: i32 = 3221;
pub const R_bare_label_keyword_370: i32 = 3222;
pub const R_bare_label_keyword_371: i32 = 3223;
pub const R_bare_label_keyword_372: i32 = 3224;
pub const R_bare_label_keyword_373: i32 = 3225;
pub const R_bare_label_keyword_374: i32 = 3226;
pub const R_bare_label_keyword_375: i32 = 3227;
pub const R_bare_label_keyword_376: i32 = 3228;
pub const R_bare_label_keyword_377: i32 = 3229;
pub const R_bare_label_keyword_378: i32 = 3230;
pub const R_bare_label_keyword_379: i32 = 3231;
pub const R_bare_label_keyword_380: i32 = 3232;
pub const R_bare_label_keyword_381: i32 = 3233;
pub const R_bare_label_keyword_382: i32 = 3234;
pub const R_bare_label_keyword_383: i32 = 3235;
pub const R_bare_label_keyword_384: i32 = 3236;
pub const R_bare_label_keyword_385: i32 = 3237;
pub const R_bare_label_keyword_386: i32 = 3238;
pub const R_bare_label_keyword_387: i32 = 3239;
pub const R_bare_label_keyword_388: i32 = 3240;
pub const R_bare_label_keyword_389: i32 = 3241;
pub const R_bare_label_keyword_390: i32 = 3242;
pub const R_bare_label_keyword_391: i32 = 3243;
pub const R_bare_label_keyword_392: i32 = 3244;
pub const R_bare_label_keyword_393: i32 = 3245;
pub const R_bare_label_keyword_394: i32 = 3246;
pub const R_bare_label_keyword_395: i32 = 3247;
pub const R_bare_label_keyword_396: i32 = 3248;
pub const R_bare_label_keyword_397: i32 = 3249;
pub const R_bare_label_keyword_398: i32 = 3250;
pub const R_bare_label_keyword_399: i32 = 3251;
pub const R_bare_label_keyword_400: i32 = 3252;
pub const R_bare_label_keyword_401: i32 = 3253;
pub const R_bare_label_keyword_402: i32 = 3254;
pub const R_bare_label_keyword_403: i32 = 3255;
pub const R_bare_label_keyword_404: i32 = 3256;
pub const R_bare_label_keyword_405: i32 = 3257;
pub const R_bare_label_keyword_406: i32 = 3258;
pub const R_bare_label_keyword_407: i32 = 3259;
pub const R_bare_label_keyword_408: i32 = 3260;
pub const R_bare_label_keyword_409: i32 = 3261;
pub const R_bare_label_keyword_410: i32 = 3262;
pub const R_bare_label_keyword_411: i32 = 3263;
pub const R_bare_label_keyword_412: i32 = 3264;
pub const R_bare_label_keyword_413: i32 = 3265;
pub const R_bare_label_keyword_414: i32 = 3266;
pub const R_bare_label_keyword_415: i32 = 3267;
pub const R_bare_label_keyword_416: i32 = 3268;
pub const R_bare_label_keyword_417: i32 = 3269;
pub const R_bare_label_keyword_418: i32 = 3270;
pub const R_bare_label_keyword_419: i32 = 3271;
pub const R_bare_label_keyword_420: i32 = 3272;
pub const R_bare_label_keyword_421: i32 = 3273;
pub const R_bare_label_keyword_422: i32 = 3274;
pub const R_bare_label_keyword_423: i32 = 3275;
pub const R_bare_label_keyword_424: i32 = 3276;
pub const R_bare_label_keyword_425: i32 = 3277;
pub const R_bare_label_keyword_426: i32 = 3278;
pub const R_bare_label_keyword_427: i32 = 3279;
pub const R_bare_label_keyword_428: i32 = 3280;
pub const R_bare_label_keyword_429: i32 = 3281;
pub const R_bare_label_keyword_430: i32 = 3282;
pub const R_bare_label_keyword_431: i32 = 3283;
pub const R_bare_label_keyword_432: i32 = 3284;

pub static RULE_TEXT: &[&str] = &[
    "parse_toplevel:stmtmulti","parse_toplevel:MODE_TYPE_NAME Typename","parse_toplevel:MODE_PLPGSQL_EXPR PLpgSQL_Expr","parse_toplevel:MODE_PLPGSQL_ASSIGN1 PLAssignStmt","parse_toplevel:MODE_PLPGSQL_ASSIGN2 PLAssignStmt","parse_toplevel:MODE_PLPGSQL_ASSIGN3 PLAssignStmt","stmtmulti:stmtmulti ';' toplevel_stmt","stmtmulti:toplevel_stmt",
    "toplevel_stmt:stmt","toplevel_stmt:TransactionStmtLegacy","stmt:AlterEventTrigStmt","stmt:AlterCollationStmt","stmt:AlterDatabaseStmt","stmt:AlterDatabaseSetStmt","stmt:AlterDefaultPrivilegesStmt","stmt:AlterDomainStmt",
    "stmt:AlterEnumStmt","stmt:AlterExtensionStmt","stmt:AlterExtensionContentsStmt","stmt:AlterFdwStmt","stmt:AlterForeignServerStmt","stmt:AlterFunctionStmt","stmt:AlterGroupStmt","stmt:AlterObjectDependsStmt",
    "stmt:AlterObjectSchemaStmt","stmt:AlterOwnerStmt","stmt:AlterOperatorStmt","stmt:AlterTypeStmt","stmt:AlterPolicyStmt","stmt:AlterSeqStmt","stmt:AlterSystemStmt","stmt:AlterTableStmt",
    "stmt:AlterTblSpcStmt","stmt:AlterCompositeTypeStmt","stmt:AlterPublicationStmt","stmt:AlterRoleSetStmt","stmt:AlterRoleStmt","stmt:AlterSubscriptionStmt","stmt:AlterStatsStmt","stmt:AlterTSConfigurationStmt",
    "stmt:AlterTSDictionaryStmt","stmt:AlterUserMappingStmt","stmt:AnalyzeStmt","stmt:CallStmt","stmt:CheckPointStmt","stmt:ClosePortalStmt","stmt:ClusterStmt","stmt:CommentStmt",
    "stmt:ConstraintsSetStmt","stmt:CopyStmt","stmt:CreateAmStmt","stmt:CreateAsStmt","stmt:CreateAssertionStmt","stmt:CreateCastStmt","stmt:CreateConversionStmt","stmt:CreateDomainStmt",
    "stmt:CreateExtensionStmt","stmt:CreateFdwStmt","stmt:CreateForeignServerStmt","stmt:CreateForeignTableStmt","stmt:CreateFunctionStmt","stmt:CreateGroupStmt","stmt:CreateMatViewStmt","stmt:CreateOpClassStmt",
    "stmt:CreateOpFamilyStmt","stmt:CreatePublicationStmt","stmt:AlterOpFamilyStmt","stmt:CreatePolicyStmt","stmt:CreatePLangStmt","stmt:CreateSchemaStmt","stmt:CreateSeqStmt","stmt:CreateStmt",
    "stmt:CreateSubscriptionStmt","stmt:CreateStatsStmt","stmt:CreateTableSpaceStmt","stmt:CreateTransformStmt","stmt:CreateTrigStmt","stmt:CreateEventTrigStmt","stmt:CreateRoleStmt","stmt:CreateUserStmt",
    "stmt:CreateUserMappingStmt","stmt:CreatedbStmt","stmt:DeallocateStmt","stmt:DeclareCursorStmt","stmt:DefineStmt","stmt:DeleteStmt","stmt:DiscardStmt","stmt:DoStmt",
    "stmt:DropCastStmt","stmt:DropOpClassStmt","stmt:DropOpFamilyStmt","stmt:DropOwnedStmt","stmt:DropStmt","stmt:DropSubscriptionStmt","stmt:DropTableSpaceStmt","stmt:DropTransformStmt",
    "stmt:DropRoleStmt","stmt:DropUserMappingStmt","stmt:DropdbStmt","stmt:ExecuteStmt","stmt:ExplainStmt","stmt:FetchStmt","stmt:GrantStmt","stmt:GrantRoleStmt",
    "stmt:ImportForeignSchemaStmt","stmt:IndexStmt","stmt:InsertStmt","stmt:ListenStmt","stmt:RefreshMatViewStmt","stmt:LoadStmt","stmt:LockStmt","stmt:MergeStmt",
    "stmt:NotifyStmt","stmt:PrepareStmt","stmt:ReassignOwnedStmt","stmt:ReindexStmt","stmt:RemoveAggrStmt","stmt:RemoveFuncStmt","stmt:RemoveOperStmt","stmt:RenameStmt",
    "stmt:RevokeStmt","stmt:RevokeRoleStmt","stmt:RuleStmt","stmt:SecLabelStmt","stmt:SelectStmt","stmt:TransactionStmt","stmt:TruncateStmt","stmt:UnlistenStmt",
    "stmt:UpdateStmt","stmt:VacuumStmt","stmt:VariableResetStmt","stmt:VariableSetStmt","stmt:VariableShowStmt","stmt:ViewStmt","stmt: /* EMPTY */","opt_single_name:ColId",
    "opt_single_name: /* EMPTY */","opt_qualified_name:any_name","opt_qualified_name: /* EMPTY */","opt_concurrently:CONCURRENTLY","opt_concurrently: /* EMPTY */","opt_drop_behavior:CASCADE","opt_drop_behavior:RESTRICT","opt_drop_behavior: /* EMPTY */",
    "CallStmt:CALL func_application","CreateRoleStmt:CREATE ROLE RoleId opt_with OptRoleList","opt_with:WITH","opt_with:WITH_LA","opt_with: /* EMPTY */","OptRoleList:OptRoleList CreateOptRoleElem","OptRoleList: /* EMPTY */","AlterOptRoleList:AlterOptRoleList AlterOptRoleElem",
    "AlterOptRoleList: /* EMPTY */","AlterOptRoleElem:PASSWORD Sconst","AlterOptRoleElem:PASSWORD NULL_P","AlterOptRoleElem:ENCRYPTED PASSWORD Sconst","AlterOptRoleElem:UNENCRYPTED PASSWORD Sconst","AlterOptRoleElem:INHERIT","AlterOptRoleElem:CONNECTION LIMIT SignedIconst","AlterOptRoleElem:VALID UNTIL Sconst",
    "AlterOptRoleElem:USER role_list","AlterOptRoleElem:IDENT","CreateOptRoleElem:AlterOptRoleElem","CreateOptRoleElem:SYSID Iconst","CreateOptRoleElem:ADMIN role_list","CreateOptRoleElem:ROLE role_list","CreateOptRoleElem:IN_P ROLE role_list","CreateOptRoleElem:IN_P GROUP_P role_list",
    "CreateUserStmt:CREATE USER RoleId opt_with OptRoleList","AlterRoleStmt:ALTER ROLE RoleSpec opt_with AlterOptRoleList","AlterRoleStmt:ALTER USER RoleSpec opt_with AlterOptRoleList","opt_in_database: /* EMPTY */","opt_in_database:IN_P DATABASE name","AlterRoleSetStmt:ALTER ROLE RoleSpec opt_in_database SetResetClause","AlterRoleSetStmt:ALTER ROLE ALL opt_in_database SetResetClause","AlterRoleSetStmt:ALTER USER RoleSpec opt_in_database SetResetClause",
    "AlterRoleSetStmt:ALTER USER ALL opt_in_database SetResetClause","DropRoleStmt:DROP ROLE role_list","DropRoleStmt:DROP ROLE IF_P EXISTS role_list","DropRoleStmt:DROP USER role_list","DropRoleStmt:DROP USER IF_P EXISTS role_list","DropRoleStmt:DROP GROUP_P role_list","DropRoleStmt:DROP GROUP_P IF_P EXISTS role_list","CreateGroupStmt:CREATE GROUP_P RoleId opt_with OptRoleList",
    "AlterGroupStmt:ALTER GROUP_P RoleSpec add_drop USER role_list","add_drop:ADD_P","add_drop:DROP","CreateSchemaStmt:CREATE SCHEMA opt_single_name AUTHORIZATION RoleSpec OptSchemaEltList","CreateSchemaStmt:CREATE SCHEMA ColId OptSchemaEltList","CreateSchemaStmt:CREATE SCHEMA IF_P NOT EXISTS opt_single_name AUTHORIZATION RoleSpec OptSchemaEltList","CreateSchemaStmt:CREATE SCHEMA IF_P NOT EXISTS ColId OptSchemaEltList","OptSchemaEltList:OptSchemaEltList schema_stmt",
    "OptSchemaEltList: /* EMPTY */","schema_stmt:CreateStmt","schema_stmt:IndexStmt","schema_stmt:CreateSeqStmt","schema_stmt:CreateTrigStmt","schema_stmt:GrantStmt","schema_stmt:ViewStmt","VariableSetStmt:SET set_rest",
    "VariableSetStmt:SET LOCAL set_rest","VariableSetStmt:SET SESSION set_rest","set_rest:TRANSACTION transaction_mode_list","set_rest:SESSION CHARACTERISTICS AS TRANSACTION transaction_mode_list","set_rest:set_rest_more","generic_set:var_name TO var_list","generic_set:var_name '=' var_list","generic_set:var_name TO DEFAULT",
    "generic_set:var_name '=' DEFAULT","set_rest_more:generic_set","set_rest_more:var_name FROM CURRENT_P","set_rest_more:TIME ZONE zone_value","set_rest_more:CATALOG_P Sconst","set_rest_more:SCHEMA Sconst","set_rest_more:NAMES opt_encoding","set_rest_more:ROLE NonReservedWord_or_Sconst",
    "set_rest_more:SESSION AUTHORIZATION NonReservedWord_or_Sconst","set_rest_more:SESSION AUTHORIZATION DEFAULT","set_rest_more:XML_P OPTION document_or_content","set_rest_more:TRANSACTION SNAPSHOT Sconst","var_name:ColId","var_name:var_name '.' ColId","var_list:var_value","var_list:var_list ',' var_value",
    "var_value:opt_boolean_or_string","var_value:NumericOnly","iso_level:READ UNCOMMITTED","iso_level:READ COMMITTED","iso_level:REPEATABLE READ","iso_level:SERIALIZABLE","opt_boolean_or_string:TRUE_P","opt_boolean_or_string:FALSE_P",
    "opt_boolean_or_string:ON","opt_boolean_or_string:NonReservedWord_or_Sconst","zone_value:Sconst","zone_value:IDENT","zone_value:ConstInterval Sconst opt_interval","zone_value:ConstInterval '(' Iconst ')' Sconst","zone_value:NumericOnly","zone_value:DEFAULT",
    "zone_value:LOCAL","opt_encoding:Sconst","opt_encoding:DEFAULT","opt_encoding: /* EMPTY */","NonReservedWord_or_Sconst:NonReservedWord","NonReservedWord_or_Sconst:Sconst","VariableResetStmt:RESET reset_rest","reset_rest:generic_reset",
    "reset_rest:TIME ZONE","reset_rest:TRANSACTION ISOLATION LEVEL","reset_rest:SESSION AUTHORIZATION","generic_reset:var_name","generic_reset:ALL","SetResetClause:SET set_rest","SetResetClause:VariableResetStmt","FunctionSetResetClause:SET set_rest_more",
    "FunctionSetResetClause:VariableResetStmt","VariableShowStmt:SHOW var_name","VariableShowStmt:SHOW TIME ZONE","VariableShowStmt:SHOW TRANSACTION ISOLATION LEVEL","VariableShowStmt:SHOW SESSION AUTHORIZATION","VariableShowStmt:SHOW ALL","ConstraintsSetStmt:SET CONSTRAINTS constraints_set_list constraints_set_mode","constraints_set_list:ALL",
    "constraints_set_list:qualified_name_list","constraints_set_mode:DEFERRED","constraints_set_mode:IMMEDIATE","CheckPointStmt:CHECKPOINT","DiscardStmt:DISCARD ALL","DiscardStmt:DISCARD TEMP","DiscardStmt:DISCARD TEMPORARY","DiscardStmt:DISCARD PLANS",
    "DiscardStmt:DISCARD SEQUENCES","AlterTableStmt:ALTER TABLE relation_expr alter_table_cmds","AlterTableStmt:ALTER TABLE IF_P EXISTS relation_expr alter_table_cmds","AlterTableStmt:ALTER TABLE relation_expr partition_cmd","AlterTableStmt:ALTER TABLE IF_P EXISTS relation_expr partition_cmd","AlterTableStmt:ALTER TABLE ALL IN_P TABLESPACE name SET TABLESPACE name opt_nowait","AlterTableStmt:ALTER TABLE ALL IN_P TABLESPACE name OWNED BY role_list SET TABLESPACE name opt_nowait","AlterTableStmt:ALTER INDEX qualified_name alter_table_cmds",
    "AlterTableStmt:ALTER INDEX IF_P EXISTS qualified_name alter_table_cmds","AlterTableStmt:ALTER INDEX qualified_name index_partition_cmd","AlterTableStmt:ALTER INDEX ALL IN_P TABLESPACE name SET TABLESPACE name opt_nowait","AlterTableStmt:ALTER INDEX ALL IN_P TABLESPACE name OWNED BY role_list SET TABLESPACE name opt_nowait","AlterTableStmt:ALTER SEQUENCE qualified_name alter_table_cmds","AlterTableStmt:ALTER SEQUENCE IF_P EXISTS qualified_name alter_table_cmds","AlterTableStmt:ALTER VIEW qualified_name alter_table_cmds","AlterTableStmt:ALTER VIEW IF_P EXISTS qualified_name alter_table_cmds",
    "AlterTableStmt:ALTER MATERIALIZED VIEW qualified_name alter_table_cmds","AlterTableStmt:ALTER MATERIALIZED VIEW IF_P EXISTS qualified_name alter_table_cmds","AlterTableStmt:ALTER MATERIALIZED VIEW ALL IN_P TABLESPACE name SET TABLESPACE name opt_nowait","AlterTableStmt:ALTER MATERIALIZED VIEW ALL IN_P TABLESPACE name OWNED BY role_list SET TABLESPACE name opt_nowait","AlterTableStmt:ALTER FOREIGN TABLE relation_expr alter_table_cmds","AlterTableStmt:ALTER FOREIGN TABLE IF_P EXISTS relation_expr alter_table_cmds","alter_table_cmds:alter_table_cmd","alter_table_cmds:alter_table_cmds ',' alter_table_cmd",
    "partition_cmd:ATTACH PARTITION qualified_name PartitionBoundSpec","partition_cmd:DETACH PARTITION qualified_name opt_concurrently","partition_cmd:DETACH PARTITION qualified_name FINALIZE","index_partition_cmd:ATTACH PARTITION qualified_name","alter_table_cmd:ADD_P columnDef","alter_table_cmd:ADD_P IF_P NOT EXISTS columnDef","alter_table_cmd:ADD_P COLUMN columnDef","alter_table_cmd:ADD_P COLUMN IF_P NOT EXISTS columnDef",
    "alter_table_cmd:ALTER opt_column ColId alter_column_default","alter_table_cmd:ALTER opt_column ColId DROP NOT NULL_P","alter_table_cmd:ALTER opt_column ColId SET NOT NULL_P","alter_table_cmd:ALTER opt_column ColId DROP EXPRESSION","alter_table_cmd:ALTER opt_column ColId DROP EXPRESSION IF_P EXISTS","alter_table_cmd:ALTER opt_column ColId SET STATISTICS SignedIconst","alter_table_cmd:ALTER opt_column Iconst SET STATISTICS SignedIconst","alter_table_cmd:ALTER opt_column ColId SET reloptions",
    "alter_table_cmd:ALTER opt_column ColId RESET reloptions","alter_table_cmd:ALTER opt_column ColId SET column_storage","alter_table_cmd:ALTER opt_column ColId SET column_compression","alter_table_cmd:ALTER opt_column ColId ADD_P GENERATED generated_when AS IDENTITY_P OptParenthesizedSeqOptList","alter_table_cmd:ALTER opt_column ColId alter_identity_column_option_list","alter_table_cmd:ALTER opt_column ColId DROP IDENTITY_P","alter_table_cmd:ALTER opt_column ColId DROP IDENTITY_P IF_P EXISTS","alter_table_cmd:DROP opt_column IF_P EXISTS ColId opt_drop_behavior",
    "alter_table_cmd:DROP opt_column ColId opt_drop_behavior","alter_table_cmd:ALTER opt_column ColId opt_set_data TYPE_P Typename opt_collate_clause alter_using","alter_table_cmd:ALTER opt_column ColId alter_generic_options","alter_table_cmd:ADD_P TableConstraint","alter_table_cmd:ALTER CONSTRAINT name ConstraintAttributeSpec","alter_table_cmd:VALIDATE CONSTRAINT name","alter_table_cmd:DROP CONSTRAINT IF_P EXISTS name opt_drop_behavior","alter_table_cmd:DROP CONSTRAINT name opt_drop_behavior",
    "alter_table_cmd:SET WITHOUT OIDS","alter_table_cmd:CLUSTER ON name","alter_table_cmd:SET WITHOUT CLUSTER","alter_table_cmd:SET LOGGED","alter_table_cmd:SET UNLOGGED","alter_table_cmd:ENABLE_P TRIGGER name","alter_table_cmd:ENABLE_P ALWAYS TRIGGER name","alter_table_cmd:ENABLE_P REPLICA TRIGGER name",
    "alter_table_cmd:ENABLE_P TRIGGER ALL","alter_table_cmd:ENABLE_P TRIGGER USER","alter_table_cmd:DISABLE_P TRIGGER name","alter_table_cmd:DISABLE_P TRIGGER ALL","alter_table_cmd:DISABLE_P TRIGGER USER","alter_table_cmd:ENABLE_P RULE name","alter_table_cmd:ENABLE_P ALWAYS RULE name","alter_table_cmd:ENABLE_P REPLICA RULE name",
    "alter_table_cmd:DISABLE_P RULE name","alter_table_cmd:INHERIT qualified_name","alter_table_cmd:NO INHERIT qualified_name","alter_table_cmd:OF any_name","alter_table_cmd:NOT OF","alter_table_cmd:OWNER TO RoleSpec","alter_table_cmd:SET ACCESS METHOD name","alter_table_cmd:SET TABLESPACE name",
    "alter_table_cmd:SET reloptions","alter_table_cmd:RESET reloptions","alter_table_cmd:REPLICA IDENTITY_P replica_identity","alter_table_cmd:ENABLE_P ROW LEVEL SECURITY","alter_table_cmd:DISABLE_P ROW LEVEL SECURITY","alter_table_cmd:FORCE ROW LEVEL SECURITY","alter_table_cmd:NO FORCE ROW LEVEL SECURITY","alter_table_cmd:alter_generic_options",
    "alter_column_default:SET DEFAULT a_expr","alter_column_default:DROP DEFAULT","opt_collate_clause:COLLATE any_name","opt_collate_clause: /* EMPTY */","alter_using:USING a_expr","alter_using: /* EMPTY */","replica_identity:NOTHING","replica_identity:FULL",
    "replica_identity:DEFAULT","replica_identity:USING INDEX name","reloptions:'(' reloption_list ')'","opt_reloptions:WITH reloptions","opt_reloptions: /* EMPTY */","reloption_list:reloption_elem","reloption_list:reloption_list ',' reloption_elem","reloption_elem:ColLabel '=' def_arg",
    "reloption_elem:ColLabel","reloption_elem:ColLabel '.' ColLabel '=' def_arg","reloption_elem:ColLabel '.' ColLabel","alter_identity_column_option_list:alter_identity_column_option","alter_identity_column_option_list:alter_identity_column_option_list alter_identity_column_option","alter_identity_column_option:RESTART","alter_identity_column_option:RESTART opt_with NumericOnly","alter_identity_column_option:SET SeqOptElem",
    "alter_identity_column_option:SET GENERATED generated_when","PartitionBoundSpec:FOR VALUES WITH '(' hash_partbound ')'","PartitionBoundSpec:FOR VALUES IN_P '(' expr_list ')'","PartitionBoundSpec:FOR VALUES FROM '(' expr_list ')' TO '(' expr_list ')'","PartitionBoundSpec:DEFAULT","hash_partbound_elem:NonReservedWord Iconst","hash_partbound:hash_partbound_elem","hash_partbound:hash_partbound ',' hash_partbound_elem",
    "AlterCompositeTypeStmt:ALTER TYPE_P any_name alter_type_cmds","alter_type_cmds:alter_type_cmd","alter_type_cmds:alter_type_cmds ',' alter_type_cmd","alter_type_cmd:ADD_P ATTRIBUTE TableFuncElement opt_drop_behavior","alter_type_cmd:DROP ATTRIBUTE IF_P EXISTS ColId opt_drop_behavior","alter_type_cmd:DROP ATTRIBUTE ColId opt_drop_behavior","alter_type_cmd:ALTER ATTRIBUTE ColId opt_set_data TYPE_P Typename opt_collate_clause opt_drop_behavior","ClosePortalStmt:CLOSE cursor_name",
    "ClosePortalStmt:CLOSE ALL","CopyStmt:COPY opt_binary qualified_name opt_column_list copy_from opt_program copy_file_name copy_delimiter opt_with copy_options where_clause","CopyStmt:COPY '(' PreparableStmt ')' TO opt_program copy_file_name opt_with copy_options","copy_from:FROM","copy_from:TO","opt_program:PROGRAM","opt_program: /* EMPTY */","copy_file_name:Sconst",
    "copy_file_name:STDIN","copy_file_name:STDOUT","copy_options:copy_opt_list","copy_options:'(' copy_generic_opt_list ')'","copy_opt_list:copy_opt_list copy_opt_item","copy_opt_list: /* EMPTY */","copy_opt_item:BINARY","copy_opt_item:FREEZE",
    "copy_opt_item:DELIMITER opt_as Sconst","copy_opt_item:NULL_P opt_as Sconst","copy_opt_item:CSV","copy_opt_item:HEADER_P","copy_opt_item:QUOTE opt_as Sconst","copy_opt_item:ESCAPE opt_as Sconst","copy_opt_item:FORCE QUOTE columnList","copy_opt_item:FORCE QUOTE '*'",
    "copy_opt_item:FORCE NOT NULL_P columnList","copy_opt_item:FORCE NULL_P columnList","copy_opt_item:ENCODING Sconst","opt_binary:BINARY","opt_binary: /* EMPTY */","copy_delimiter:opt_using DELIMITERS Sconst","copy_delimiter: /* EMPTY */","opt_using:USING",
    "opt_using: /* EMPTY */","copy_generic_opt_list:copy_generic_opt_elem","copy_generic_opt_list:copy_generic_opt_list ',' copy_generic_opt_elem","copy_generic_opt_elem:ColLabel copy_generic_opt_arg","copy_generic_opt_arg:opt_boolean_or_string","copy_generic_opt_arg:NumericOnly","copy_generic_opt_arg:'*'","copy_generic_opt_arg:'(' copy_generic_opt_arg_list ')'",
    "copy_generic_opt_arg: /* EMPTY */","copy_generic_opt_arg_list:copy_generic_opt_arg_list_item","copy_generic_opt_arg_list:copy_generic_opt_arg_list ',' copy_generic_opt_arg_list_item","copy_generic_opt_arg_list_item:opt_boolean_or_string","CreateStmt:CREATE OptTemp TABLE qualified_name '(' OptTableElementList ')' OptInherit OptPartitionSpec table_access_method_clause OptWith OnCommitOption OptTableSpace","CreateStmt:CREATE OptTemp TABLE IF_P NOT EXISTS qualified_name '(' OptTableElementList ')' OptInherit OptPartitionSpec table_access_method_clause OptWith OnCommitOption OptTableSpace","CreateStmt:CREATE OptTemp TABLE qualified_name OF any_name OptTypedTableElementList OptPartitionSpec table_access_method_clause OptWith OnCommitOption OptTableSpace","CreateStmt:CREATE OptTemp TABLE IF_P NOT EXISTS qualified_name OF any_name OptTypedTableElementList OptPartitionSpec table_access_method_clause OptWith OnCommitOption OptTableSpace",
    "CreateStmt:CREATE OptTemp TABLE qualified_name PARTITION OF qualified_name OptTypedTableElementList PartitionBoundSpec OptPartitionSpec table_access_method_clause OptWith OnCommitOption OptTableSpace","CreateStmt:CREATE OptTemp TABLE IF_P NOT EXISTS qualified_name PARTITION OF qualified_name OptTypedTableElementList PartitionBoundSpec OptPartitionSpec table_access_method_clause OptWith OnCommitOption OptTableSpace","OptTemp:TEMPORARY","OptTemp:TEMP","OptTemp:LOCAL TEMPORARY","OptTemp:LOCAL TEMP","OptTemp:GLOBAL TEMPORARY","OptTemp:GLOBAL TEMP",
    "OptTemp:UNLOGGED","OptTemp: /* EMPTY */","OptTableElementList:TableElementList","OptTableElementList: /* EMPTY */","OptTypedTableElementList:'(' TypedTableElementList ')'","OptTypedTableElementList: /* EMPTY */","TableElementList:TableElement","TableElementList:TableElementList ',' TableElement",
    "TypedTableElementList:TypedTableElement","TypedTableElementList:TypedTableElementList ',' TypedTableElement","TableElement:columnDef","TableElement:TableLikeClause","TableElement:TableConstraint","TypedTableElement:columnOptions","TypedTableElement:TableConstraint","columnDef:ColId Typename opt_column_storage opt_column_compression create_generic_options ColQualList",
    "columnOptions:ColId ColQualList","columnOptions:ColId WITH OPTIONS ColQualList","column_compression:COMPRESSION ColId","column_compression:COMPRESSION DEFAULT","opt_column_compression:column_compression","opt_column_compression: /* EMPTY */","column_storage:STORAGE ColId","column_storage:STORAGE DEFAULT",
    "opt_column_storage:column_storage","opt_column_storage: /* EMPTY */","ColQualList:ColQualList ColConstraint","ColQualList: /* EMPTY */","ColConstraint:CONSTRAINT name ColConstraintElem","ColConstraint:ColConstraintElem","ColConstraint:ConstraintAttr","ColConstraint:COLLATE any_name",
    "ColConstraintElem:NOT NULL_P","ColConstraintElem:NULL_P","ColConstraintElem:UNIQUE opt_unique_null_treatment opt_definition OptConsTableSpace","ColConstraintElem:PRIMARY KEY opt_definition OptConsTableSpace","ColConstraintElem:CHECK '(' a_expr ')' opt_no_inherit","ColConstraintElem:DEFAULT b_expr","ColConstraintElem:GENERATED generated_when AS IDENTITY_P OptParenthesizedSeqOptList","ColConstraintElem:GENERATED generated_when AS '(' a_expr ')' STORED",
    "ColConstraintElem:REFERENCES qualified_name opt_column_list key_match key_actions","opt_unique_null_treatment:NULLS_P DISTINCT","opt_unique_null_treatment:NULLS_P NOT DISTINCT","opt_unique_null_treatment: /* EMPTY */","generated_when:ALWAYS","generated_when:BY DEFAULT","ConstraintAttr:DEFERRABLE","ConstraintAttr:NOT DEFERRABLE",
    "ConstraintAttr:INITIALLY DEFERRED","ConstraintAttr:INITIALLY IMMEDIATE","TableLikeClause:LIKE qualified_name TableLikeOptionList","TableLikeOptionList:TableLikeOptionList INCLUDING TableLikeOption","TableLikeOptionList:TableLikeOptionList EXCLUDING TableLikeOption","TableLikeOptionList: /* EMPTY */","TableLikeOption:COMMENTS","TableLikeOption:COMPRESSION",
    "TableLikeOption:CONSTRAINTS","TableLikeOption:DEFAULTS","TableLikeOption:IDENTITY_P","TableLikeOption:GENERATED","TableLikeOption:INDEXES","TableLikeOption:STATISTICS","TableLikeOption:STORAGE","TableLikeOption:ALL",
    "TableConstraint:CONSTRAINT name ConstraintElem","TableConstraint:ConstraintElem","ConstraintElem:CHECK '(' a_expr ')' ConstraintAttributeSpec","ConstraintElem:UNIQUE opt_unique_null_treatment '(' columnList ')' opt_c_include opt_definition OptConsTableSpace ConstraintAttributeSpec","ConstraintElem:UNIQUE ExistingIndex ConstraintAttributeSpec","ConstraintElem:PRIMARY KEY '(' columnList ')' opt_c_include opt_definition OptConsTableSpace ConstraintAttributeSpec","ConstraintElem:PRIMARY KEY ExistingIndex ConstraintAttributeSpec","ConstraintElem:EXCLUDE access_method_clause '(' ExclusionConstraintList ')' opt_c_include opt_definition OptConsTableSpace OptWhereClause ConstraintAttributeSpec",
    "ConstraintElem:FOREIGN KEY '(' columnList ')' REFERENCES qualified_name opt_column_list key_match key_actions ConstraintAttributeSpec","opt_no_inherit:NO INHERIT","opt_no_inherit: /* EMPTY */","opt_column_list:'(' columnList ')'","opt_column_list: /* EMPTY */","columnList:columnElem","columnList:columnList ',' columnElem","columnElem:ColId",
    "opt_c_include:INCLUDE '(' columnList ')'","opt_c_include: /* EMPTY */","key_match:MATCH FULL","key_match:MATCH PARTIAL","key_match:MATCH SIMPLE","key_match: /* EMPTY */","ExclusionConstraintList:ExclusionConstraintElem","ExclusionConstraintList:ExclusionConstraintList ',' ExclusionConstraintElem",
    "ExclusionConstraintElem:index_elem WITH any_operator","ExclusionConstraintElem:index_elem WITH OPERATOR '(' any_operator ')'","OptWhereClause:WHERE '(' a_expr ')'","OptWhereClause: /* EMPTY */","key_actions:key_update","key_actions:key_delete","key_actions:key_update key_delete","key_actions:key_delete key_update",
    "key_actions: /* EMPTY */","key_update:ON UPDATE key_action","key_delete:ON DELETE_P key_action","key_action:NO ACTION","key_action:RESTRICT","key_action:CASCADE","key_action:SET NULL_P opt_column_list","key_action:SET DEFAULT opt_column_list",
    "OptInherit:INHERITS '(' qualified_name_list ')'","OptInherit: /* EMPTY */","OptPartitionSpec:PartitionSpec","OptPartitionSpec: /* EMPTY */","PartitionSpec:PARTITION BY ColId '(' part_params ')'","part_params:part_elem","part_params:part_params ',' part_elem","part_elem:ColId opt_collate opt_qualified_name",
    "part_elem:func_expr_windowless opt_collate opt_qualified_name","part_elem:'(' a_expr ')' opt_collate opt_qualified_name","table_access_method_clause:USING name","table_access_method_clause: /* EMPTY */","OptWith:WITH reloptions","OptWith:WITHOUT OIDS","OptWith: /* EMPTY */","OnCommitOption:ON COMMIT DROP",
    "OnCommitOption:ON COMMIT DELETE_P ROWS","OnCommitOption:ON COMMIT PRESERVE ROWS","OnCommitOption: /* EMPTY */","OptTableSpace:TABLESPACE name","OptTableSpace: /* EMPTY */","OptConsTableSpace:USING INDEX TABLESPACE name","OptConsTableSpace: /* EMPTY */","ExistingIndex:USING INDEX name",
    "CreateStatsStmt:CREATE STATISTICS opt_qualified_name opt_name_list ON stats_params FROM from_list","CreateStatsStmt:CREATE STATISTICS IF_P NOT EXISTS any_name opt_name_list ON stats_params FROM from_list","stats_params:stats_param","stats_params:stats_params ',' stats_param","stats_param:ColId","stats_param:func_expr_windowless","stats_param:'(' a_expr ')'","AlterStatsStmt:ALTER STATISTICS any_name SET STATISTICS SignedIconst",
    "AlterStatsStmt:ALTER STATISTICS IF_P EXISTS any_name SET STATISTICS SignedIconst","CreateAsStmt:CREATE OptTemp TABLE create_as_target AS SelectStmt opt_with_data","CreateAsStmt:CREATE OptTemp TABLE IF_P NOT EXISTS create_as_target AS SelectStmt opt_with_data","create_as_target:qualified_name opt_column_list table_access_method_clause OptWith OnCommitOption OptTableSpace","opt_with_data:WITH DATA_P","opt_with_data:WITH NO DATA_P","opt_with_data: /* EMPTY */","CreateMatViewStmt:CREATE OptNoLog MATERIALIZED VIEW create_mv_target AS SelectStmt opt_with_data",
    "CreateMatViewStmt:CREATE OptNoLog MATERIALIZED VIEW IF_P NOT EXISTS create_mv_target AS SelectStmt opt_with_data","create_mv_target:qualified_name opt_column_list table_access_method_clause opt_reloptions OptTableSpace","OptNoLog:UNLOGGED","OptNoLog: /* EMPTY */","RefreshMatViewStmt:REFRESH MATERIALIZED VIEW opt_concurrently qualified_name opt_with_data","CreateSeqStmt:CREATE OptTemp SEQUENCE qualified_name OptSeqOptList","CreateSeqStmt:CREATE OptTemp SEQUENCE IF_P NOT EXISTS qualified_name OptSeqOptList","AlterSeqStmt:ALTER SEQUENCE qualified_name SeqOptList",
    "AlterSeqStmt:ALTER SEQUENCE IF_P EXISTS qualified_name SeqOptList","OptSeqOptList:SeqOptList","OptSeqOptList: /* EMPTY */","OptParenthesizedSeqOptList:'(' SeqOptList ')'","OptParenthesizedSeqOptList: /* EMPTY */","SeqOptList:SeqOptElem","SeqOptList:SeqOptList SeqOptElem","SeqOptElem:AS SimpleTypename",
    "SeqOptElem:CACHE NumericOnly","SeqOptElem:CYCLE","SeqOptElem:NO CYCLE","SeqOptElem:INCREMENT opt_by NumericOnly","SeqOptElem:LOGGED","SeqOptElem:MAXVALUE NumericOnly","SeqOptElem:MINVALUE NumericOnly","SeqOptElem:NO MAXVALUE",
    "SeqOptElem:NO MINVALUE","SeqOptElem:OWNED BY any_name","SeqOptElem:SEQUENCE NAME_P any_name","SeqOptElem:START opt_with NumericOnly","SeqOptElem:RESTART","SeqOptElem:RESTART opt_with NumericOnly","SeqOptElem:UNLOGGED","opt_by:BY",
    "opt_by: /* EMPTY */","NumericOnly:FCONST","NumericOnly:'+' FCONST","NumericOnly:'-' FCONST","NumericOnly:SignedIconst","NumericOnly_list:NumericOnly","NumericOnly_list:NumericOnly_list ',' NumericOnly","CreatePLangStmt:CREATE opt_or_replace opt_trusted opt_procedural LANGUAGE name",
    "CreatePLangStmt:CREATE opt_or_replace opt_trusted opt_procedural LANGUAGE name HANDLER handler_name opt_inline_handler opt_validator","opt_trusted:TRUSTED","opt_trusted: /* EMPTY */","handler_name:name","handler_name:name attrs","opt_inline_handler:INLINE_P handler_name","opt_inline_handler: /* EMPTY */","validator_clause:VALIDATOR handler_name",
    "validator_clause:NO VALIDATOR","opt_validator:validator_clause","opt_validator: /* EMPTY */","opt_procedural:PROCEDURAL","opt_procedural: /* EMPTY */","CreateTableSpaceStmt:CREATE TABLESPACE name OptTableSpaceOwner LOCATION Sconst opt_reloptions","OptTableSpaceOwner:OWNER RoleSpec","OptTableSpaceOwner: /* EMPTY */",
    "DropTableSpaceStmt:DROP TABLESPACE name","DropTableSpaceStmt:DROP TABLESPACE IF_P EXISTS name","CreateExtensionStmt:CREATE EXTENSION name opt_with create_extension_opt_list","CreateExtensionStmt:CREATE EXTENSION IF_P NOT EXISTS name opt_with create_extension_opt_list","create_extension_opt_list:create_extension_opt_list create_extension_opt_item","create_extension_opt_list: /* EMPTY */","create_extension_opt_item:SCHEMA name","create_extension_opt_item:VERSION_P NonReservedWord_or_Sconst",
    "create_extension_opt_item:FROM NonReservedWord_or_Sconst","create_extension_opt_item:CASCADE","AlterExtensionStmt:ALTER EXTENSION name UPDATE alter_extension_opt_list","alter_extension_opt_list:alter_extension_opt_list alter_extension_opt_item","alter_extension_opt_list: /* EMPTY */","alter_extension_opt_item:TO NonReservedWord_or_Sconst","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop object_type_name name","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop object_type_any_name any_name",
    "AlterExtensionContentsStmt:ALTER EXTENSION name add_drop AGGREGATE aggregate_with_argtypes","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop CAST '(' Typename AS Typename ')'","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop DOMAIN_P Typename","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop FUNCTION function_with_argtypes","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop OPERATOR operator_with_argtypes","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop OPERATOR CLASS any_name USING name","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop OPERATOR FAMILY any_name USING name","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop PROCEDURE function_with_argtypes",
    "AlterExtensionContentsStmt:ALTER EXTENSION name add_drop ROUTINE function_with_argtypes","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop TRANSFORM FOR Typename LANGUAGE name","AlterExtensionContentsStmt:ALTER EXTENSION name add_drop TYPE_P Typename","CreateFdwStmt:CREATE FOREIGN DATA_P WRAPPER name opt_fdw_options create_generic_options","fdw_option:HANDLER handler_name","fdw_option:NO HANDLER","fdw_option:VALIDATOR handler_name","fdw_option:NO VALIDATOR",
    "fdw_options:fdw_option","fdw_options:fdw_options fdw_option","opt_fdw_options:fdw_options","opt_fdw_options: /* EMPTY */","AlterFdwStmt:ALTER FOREIGN DATA_P WRAPPER name opt_fdw_options alter_generic_options","AlterFdwStmt:ALTER FOREIGN DATA_P WRAPPER name fdw_options","create_generic_options:OPTIONS '(' generic_option_list ')'","create_generic_options: /* EMPTY */",
    "generic_option_list:generic_option_elem","generic_option_list:generic_option_list ',' generic_option_elem","alter_generic_options:OPTIONS '(' alter_generic_option_list ')'","alter_generic_option_list:alter_generic_option_elem","alter_generic_option_list:alter_generic_option_list ',' alter_generic_option_elem","alter_generic_option_elem:generic_option_elem","alter_generic_option_elem:SET generic_option_elem","alter_generic_option_elem:ADD_P generic_option_elem",
    "alter_generic_option_elem:DROP generic_option_name","generic_option_elem:generic_option_name generic_option_arg","generic_option_name:ColLabel","generic_option_arg:Sconst","CreateForeignServerStmt:CREATE SERVER name opt_type opt_foreign_server_version FOREIGN DATA_P WRAPPER name create_generic_options","CreateForeignServerStmt:CREATE SERVER IF_P NOT EXISTS name opt_type opt_foreign_server_version FOREIGN DATA_P WRAPPER name create_generic_options","opt_type:TYPE_P Sconst","opt_type: /* EMPTY */",
    "foreign_server_version:VERSION_P Sconst","foreign_server_version:VERSION_P NULL_P","opt_foreign_server_version:foreign_server_version","opt_foreign_server_version: /* EMPTY */","AlterForeignServerStmt:ALTER SERVER name foreign_server_version alter_generic_options","AlterForeignServerStmt:ALTER SERVER name foreign_server_version","AlterForeignServerStmt:ALTER SERVER name alter_generic_options","CreateForeignTableStmt:CREATE FOREIGN TABLE qualified_name '(' OptTableElementList ')' OptInherit SERVER name create_generic_options",
    "CreateForeignTableStmt:CREATE FOREIGN TABLE IF_P NOT EXISTS qualified_name '(' OptTableElementList ')' OptInherit SERVER name create_generic_options","CreateForeignTableStmt:CREATE FOREIGN TABLE qualified_name PARTITION OF qualified_name OptTypedTableElementList PartitionBoundSpec SERVER name create_generic_options","CreateForeignTableStmt:CREATE FOREIGN TABLE IF_P NOT EXISTS qualified_name PARTITION OF qualified_name OptTypedTableElementList PartitionBoundSpec SERVER name create_generic_options","ImportForeignSchemaStmt:IMPORT_P FOREIGN SCHEMA name import_qualification FROM SERVER name INTO name create_generic_options","import_qualification_type:LIMIT TO","import_qualification_type:EXCEPT","import_qualification:import_qualification_type '(' relation_expr_list ')'","import_qualification: /* EMPTY */",
    "CreateUserMappingStmt:CREATE USER MAPPING FOR auth_ident SERVER name create_generic_options","CreateUserMappingStmt:CREATE USER MAPPING IF_P NOT EXISTS FOR auth_ident SERVER name create_generic_options","auth_ident:RoleSpec","auth_ident:USER","DropUserMappingStmt:DROP USER MAPPING FOR auth_ident SERVER name","DropUserMappingStmt:DROP USER MAPPING IF_P EXISTS FOR auth_ident SERVER name","AlterUserMappingStmt:ALTER USER MAPPING FOR auth_ident SERVER name alter_generic_options","CreatePolicyStmt:CREATE POLICY name ON qualified_name RowSecurityDefaultPermissive RowSecurityDefaultForCmd RowSecurityDefaultToRole RowSecurityOptionalExpr RowSecurityOptionalWithCheck",
    "AlterPolicyStmt:ALTER POLICY name ON qualified_name RowSecurityOptionalToRole RowSecurityOptionalExpr RowSecurityOptionalWithCheck","RowSecurityOptionalExpr:USING '(' a_expr ')'","RowSecurityOptionalExpr: /* EMPTY */","RowSecurityOptionalWithCheck:WITH CHECK '(' a_expr ')'","RowSecurityOptionalWithCheck: /* EMPTY */","RowSecurityDefaultToRole:TO role_list","RowSecurityDefaultToRole: /* EMPTY */","RowSecurityOptionalToRole:TO role_list",
    "RowSecurityOptionalToRole: /* EMPTY */","RowSecurityDefaultPermissive:AS IDENT","RowSecurityDefaultPermissive: /* EMPTY */","RowSecurityDefaultForCmd:FOR row_security_cmd","RowSecurityDefaultForCmd: /* EMPTY */","row_security_cmd:ALL","row_security_cmd:SELECT","row_security_cmd:INSERT",
    "row_security_cmd:UPDATE","row_security_cmd:DELETE_P","CreateAmStmt:CREATE ACCESS METHOD name TYPE_P am_type HANDLER handler_name","am_type:INDEX","am_type:TABLE","CreateTrigStmt:CREATE opt_or_replace TRIGGER name TriggerActionTime TriggerEvents ON qualified_name TriggerReferencing TriggerForSpec TriggerWhen EXECUTE FUNCTION_or_PROCEDURE func_name '(' TriggerFuncArgs ')'","CreateTrigStmt:CREATE opt_or_replace CONSTRAINT TRIGGER name AFTER TriggerEvents ON qualified_name OptConstrFromTable ConstraintAttributeSpec FOR EACH ROW TriggerWhen EXECUTE FUNCTION_or_PROCEDURE func_name '(' TriggerFuncArgs ')'","TriggerActionTime:BEFORE",
    "TriggerActionTime:AFTER","TriggerActionTime:INSTEAD OF","TriggerEvents:TriggerOneEvent","TriggerEvents:TriggerEvents OR TriggerOneEvent","TriggerOneEvent:INSERT","TriggerOneEvent:DELETE_P","TriggerOneEvent:UPDATE","TriggerOneEvent:UPDATE OF columnList",
    "TriggerOneEvent:TRUNCATE","TriggerReferencing:REFERENCING TriggerTransitions","TriggerReferencing: /* EMPTY */","TriggerTransitions:TriggerTransition","TriggerTransitions:TriggerTransitions TriggerTransition","TriggerTransition:TransitionOldOrNew TransitionRowOrTable opt_as TransitionRelName","TransitionOldOrNew:NEW","TransitionOldOrNew:OLD",
    "TransitionRowOrTable:TABLE","TransitionRowOrTable:ROW","TransitionRelName:ColId","TriggerForSpec:FOR TriggerForOptEach TriggerForType","TriggerForSpec: /* EMPTY */","TriggerForOptEach:EACH","TriggerForOptEach: /* EMPTY */","TriggerForType:ROW",
    "TriggerForType:STATEMENT","TriggerWhen:WHEN '(' a_expr ')'","TriggerWhen: /* EMPTY */","FUNCTION_or_PROCEDURE:FUNCTION","FUNCTION_or_PROCEDURE:PROCEDURE","TriggerFuncArgs:TriggerFuncArg","TriggerFuncArgs:TriggerFuncArgs ',' TriggerFuncArg","TriggerFuncArgs: /* EMPTY */",
    "TriggerFuncArg:Iconst","TriggerFuncArg:FCONST","TriggerFuncArg:Sconst","TriggerFuncArg:ColLabel","OptConstrFromTable:FROM qualified_name","OptConstrFromTable: /* EMPTY */","ConstraintAttributeSpec: /* EMPTY */","ConstraintAttributeSpec:ConstraintAttributeSpec ConstraintAttributeElem",
    "ConstraintAttributeElem:NOT DEFERRABLE","ConstraintAttributeElem:DEFERRABLE","ConstraintAttributeElem:INITIALLY IMMEDIATE","ConstraintAttributeElem:INITIALLY DEFERRED","ConstraintAttributeElem:NOT VALID","ConstraintAttributeElem:NO INHERIT","CreateEventTrigStmt:CREATE EVENT TRIGGER name ON ColLabel EXECUTE FUNCTION_or_PROCEDURE func_name '(' ')'","CreateEventTrigStmt:CREATE EVENT TRIGGER name ON ColLabel WHEN event_trigger_when_list EXECUTE FUNCTION_or_PROCEDURE func_name '(' ')'",
    "event_trigger_when_list:event_trigger_when_item","event_trigger_when_list:event_trigger_when_list AND event_trigger_when_item","event_trigger_when_item:ColId IN_P '(' event_trigger_value_list ')'","event_trigger_value_list:SCONST","event_trigger_value_list:event_trigger_value_list ',' SCONST","AlterEventTrigStmt:ALTER EVENT TRIGGER name enable_trigger","enable_trigger:ENABLE_P","enable_trigger:ENABLE_P REPLICA",
    "enable_trigger:ENABLE_P ALWAYS","enable_trigger:DISABLE_P","CreateAssertionStmt:CREATE ASSERTION any_name CHECK '(' a_expr ')' ConstraintAttributeSpec","DefineStmt:CREATE opt_or_replace AGGREGATE func_name aggr_args definition","DefineStmt:CREATE opt_or_replace AGGREGATE func_name old_aggr_definition","DefineStmt:CREATE OPERATOR any_operator definition","DefineStmt:CREATE TYPE_P any_name definition","DefineStmt:CREATE TYPE_P any_name",
    "DefineStmt:CREATE TYPE_P any_name AS '(' OptTableFuncElementList ')'","DefineStmt:CREATE TYPE_P any_name AS ENUM_P '(' opt_enum_val_list ')'","DefineStmt:CREATE TYPE_P any_name AS RANGE definition","DefineStmt:CREATE TEXT_P SEARCH PARSER any_name definition","DefineStmt:CREATE TEXT_P SEARCH DICTIONARY any_name definition","DefineStmt:CREATE TEXT_P SEARCH TEMPLATE any_name definition","DefineStmt:CREATE TEXT_P SEARCH CONFIGURATION any_name definition","DefineStmt:CREATE COLLATION any_name definition",
    "DefineStmt:CREATE COLLATION IF_P NOT EXISTS any_name definition","DefineStmt:CREATE COLLATION any_name FROM any_name","DefineStmt:CREATE COLLATION IF_P NOT EXISTS any_name FROM any_name","definition:'(' def_list ')'","def_list:def_elem","def_list:def_list ',' def_elem","def_elem:ColLabel '=' def_arg","def_elem:ColLabel",
    "def_arg:func_type","def_arg:reserved_keyword","def_arg:qual_all_Op","def_arg:NumericOnly","def_arg:Sconst","def_arg:NONE","old_aggr_definition:'(' old_aggr_list ')'","old_aggr_list:old_aggr_elem",
    "old_aggr_list:old_aggr_list ',' old_aggr_elem","old_aggr_elem:IDENT '=' def_arg","opt_enum_val_list:enum_val_list","opt_enum_val_list: /* EMPTY */","enum_val_list:Sconst","enum_val_list:enum_val_list ',' Sconst","AlterEnumStmt:ALTER TYPE_P any_name ADD_P VALUE_P opt_if_not_exists Sconst","AlterEnumStmt:ALTER TYPE_P any_name ADD_P VALUE_P opt_if_not_exists Sconst BEFORE Sconst",
    "AlterEnumStmt:ALTER TYPE_P any_name ADD_P VALUE_P opt_if_not_exists Sconst AFTER Sconst","AlterEnumStmt:ALTER TYPE_P any_name RENAME VALUE_P Sconst TO Sconst","opt_if_not_exists:IF_P NOT EXISTS","opt_if_not_exists: /* EMPTY */","CreateOpClassStmt:CREATE OPERATOR CLASS any_name opt_default FOR TYPE_P Typename USING name opt_opfamily AS opclass_item_list","opclass_item_list:opclass_item","opclass_item_list:opclass_item_list ',' opclass_item","opclass_item:OPERATOR Iconst any_operator opclass_purpose opt_recheck",
    "opclass_item:OPERATOR Iconst operator_with_argtypes opclass_purpose opt_recheck","opclass_item:FUNCTION Iconst function_with_argtypes","opclass_item:FUNCTION Iconst '(' type_list ')' function_with_argtypes","opclass_item:STORAGE Typename","opt_default:DEFAULT","opt_default: /* EMPTY */","opt_opfamily:FAMILY any_name","opt_opfamily: /* EMPTY */",
    "opclass_purpose:FOR SEARCH","opclass_purpose:FOR ORDER BY any_name","opclass_purpose: /* EMPTY */","opt_recheck:RECHECK","opt_recheck: /* EMPTY */","CreateOpFamilyStmt:CREATE OPERATOR FAMILY any_name USING name","AlterOpFamilyStmt:ALTER OPERATOR FAMILY any_name USING name ADD_P opclass_item_list","AlterOpFamilyStmt:ALTER OPERATOR FAMILY any_name USING name DROP opclass_drop_list",
    "opclass_drop_list:opclass_drop","opclass_drop_list:opclass_drop_list ',' opclass_drop","opclass_drop:OPERATOR Iconst '(' type_list ')'","opclass_drop:FUNCTION Iconst '(' type_list ')'","DropOpClassStmt:DROP OPERATOR CLASS any_name USING name opt_drop_behavior","DropOpClassStmt:DROP OPERATOR CLASS IF_P EXISTS any_name USING name opt_drop_behavior","DropOpFamilyStmt:DROP OPERATOR FAMILY any_name USING name opt_drop_behavior","DropOpFamilyStmt:DROP OPERATOR FAMILY IF_P EXISTS any_name USING name opt_drop_behavior",
    "DropOwnedStmt:DROP OWNED BY role_list opt_drop_behavior","ReassignOwnedStmt:REASSIGN OWNED BY role_list TO RoleSpec","DropStmt:DROP object_type_any_name IF_P EXISTS any_name_list opt_drop_behavior","DropStmt:DROP object_type_any_name any_name_list opt_drop_behavior","DropStmt:DROP drop_type_name IF_P EXISTS name_list opt_drop_behavior","DropStmt:DROP drop_type_name name_list opt_drop_behavior","DropStmt:DROP object_type_name_on_any_name name ON any_name opt_drop_behavior","DropStmt:DROP object_type_name_on_any_name IF_P EXISTS name ON any_name opt_drop_behavior",
    "DropStmt:DROP TYPE_P type_name_list opt_drop_behavior","DropStmt:DROP TYPE_P IF_P EXISTS type_name_list opt_drop_behavior","DropStmt:DROP DOMAIN_P type_name_list opt_drop_behavior","DropStmt:DROP DOMAIN_P IF_P EXISTS type_name_list opt_drop_behavior","DropStmt:DROP INDEX CONCURRENTLY any_name_list opt_drop_behavior","DropStmt:DROP INDEX CONCURRENTLY IF_P EXISTS any_name_list opt_drop_behavior","object_type_any_name:TABLE","object_type_any_name:SEQUENCE",
    "object_type_any_name:VIEW","object_type_any_name:MATERIALIZED VIEW","object_type_any_name:INDEX","object_type_any_name:FOREIGN TABLE","object_type_any_name:COLLATION","object_type_any_name:CONVERSION_P","object_type_any_name:STATISTICS","object_type_any_name:TEXT_P SEARCH PARSER",
    "object_type_any_name:TEXT_P SEARCH DICTIONARY","object_type_any_name:TEXT_P SEARCH TEMPLATE","object_type_any_name:TEXT_P SEARCH CONFIGURATION","object_type_name:drop_type_name","object_type_name:DATABASE","object_type_name:ROLE","object_type_name:SUBSCRIPTION","object_type_name:TABLESPACE",
    "drop_type_name:ACCESS METHOD","drop_type_name:EVENT TRIGGER","drop_type_name:EXTENSION","drop_type_name:FOREIGN DATA_P WRAPPER","drop_type_name:opt_procedural LANGUAGE","drop_type_name:PUBLICATION","drop_type_name:SCHEMA","drop_type_name:SERVER",
    "object_type_name_on_any_name:POLICY","object_type_name_on_any_name:RULE","object_type_name_on_any_name:TRIGGER","any_name_list:any_name","any_name_list:any_name_list ',' any_name","any_name:ColId","any_name:ColId attrs","attrs:'.' attr_name",
    "attrs:attrs '.' attr_name","type_name_list:Typename","type_name_list:type_name_list ',' Typename","TruncateStmt:TRUNCATE opt_table relation_expr_list opt_restart_seqs opt_drop_behavior","opt_restart_seqs:CONTINUE_P IDENTITY_P","opt_restart_seqs:RESTART IDENTITY_P","opt_restart_seqs: /* EMPTY */","CommentStmt:COMMENT ON object_type_any_name any_name IS comment_text",
    "CommentStmt:COMMENT ON COLUMN any_name IS comment_text","CommentStmt:COMMENT ON object_type_name name IS comment_text","CommentStmt:COMMENT ON TYPE_P Typename IS comment_text","CommentStmt:COMMENT ON DOMAIN_P Typename IS comment_text","CommentStmt:COMMENT ON AGGREGATE aggregate_with_argtypes IS comment_text","CommentStmt:COMMENT ON FUNCTION function_with_argtypes IS comment_text","CommentStmt:COMMENT ON OPERATOR operator_with_argtypes IS comment_text","CommentStmt:COMMENT ON CONSTRAINT name ON any_name IS comment_text",
    "CommentStmt:COMMENT ON CONSTRAINT name ON DOMAIN_P any_name IS comment_text","CommentStmt:COMMENT ON object_type_name_on_any_name name ON any_name IS comment_text","CommentStmt:COMMENT ON PROCEDURE function_with_argtypes IS comment_text","CommentStmt:COMMENT ON ROUTINE function_with_argtypes IS comment_text","CommentStmt:COMMENT ON TRANSFORM FOR Typename LANGUAGE name IS comment_text","CommentStmt:COMMENT ON OPERATOR CLASS any_name USING name IS comment_text","CommentStmt:COMMENT ON OPERATOR FAMILY any_name USING name IS comment_text","CommentStmt:COMMENT ON LARGE_P OBJECT_P NumericOnly IS comment_text",
    "CommentStmt:COMMENT ON CAST '(' Typename AS Typename ')' IS comment_text","comment_text:Sconst","comment_text:NULL_P","SecLabelStmt:SECURITY LABEL opt_provider ON object_type_any_name any_name IS security_label","SecLabelStmt:SECURITY LABEL opt_provider ON COLUMN any_name IS security_label","SecLabelStmt:SECURITY LABEL opt_provider ON object_type_name name IS security_label","SecLabelStmt:SECURITY LABEL opt_provider ON TYPE_P Typename IS security_label","SecLabelStmt:SECURITY LABEL opt_provider ON DOMAIN_P Typename IS security_label",
    "SecLabelStmt:SECURITY LABEL opt_provider ON AGGREGATE aggregate_with_argtypes IS security_label","SecLabelStmt:SECURITY LABEL opt_provider ON FUNCTION function_with_argtypes IS security_label","SecLabelStmt:SECURITY LABEL opt_provider ON LARGE_P OBJECT_P NumericOnly IS security_label","SecLabelStmt:SECURITY LABEL opt_provider ON PROCEDURE function_with_argtypes IS security_label","SecLabelStmt:SECURITY LABEL opt_provider ON ROUTINE function_with_argtypes IS security_label","opt_provider:FOR NonReservedWord_or_Sconst","opt_provider: /* EMPTY */","security_label:Sconst",
    "security_label:NULL_P","FetchStmt:FETCH fetch_args","FetchStmt:MOVE fetch_args","fetch_args:cursor_name","fetch_args:from_in cursor_name","fetch_args:NEXT opt_from_in cursor_name","fetch_args:PRIOR opt_from_in cursor_name","fetch_args:FIRST_P opt_from_in cursor_name",
    "fetch_args:LAST_P opt_from_in cursor_name","fetch_args:ABSOLUTE_P SignedIconst opt_from_in cursor_name","fetch_args:RELATIVE_P SignedIconst opt_from_in cursor_name","fetch_args:SignedIconst opt_from_in cursor_name","fetch_args:ALL opt_from_in cursor_name","fetch_args:FORWARD opt_from_in cursor_name","fetch_args:FORWARD SignedIconst opt_from_in cursor_name","fetch_args:FORWARD ALL opt_from_in cursor_name",
    "fetch_args:BACKWARD opt_from_in cursor_name","fetch_args:BACKWARD SignedIconst opt_from_in cursor_name","fetch_args:BACKWARD ALL opt_from_in cursor_name","from_in:FROM","from_in:IN_P","opt_from_in:from_in","opt_from_in: /* EMPTY */","GrantStmt:GRANT privileges ON privilege_target TO grantee_list opt_grant_grant_option opt_granted_by",
    "RevokeStmt:REVOKE privileges ON privilege_target FROM grantee_list opt_granted_by opt_drop_behavior","RevokeStmt:REVOKE GRANT OPTION FOR privileges ON privilege_target FROM grantee_list opt_granted_by opt_drop_behavior","privileges:privilege_list","privileges:ALL","privileges:ALL PRIVILEGES","privileges:ALL '(' columnList ')'","privileges:ALL PRIVILEGES '(' columnList ')'","privilege_list:privilege",
    "privilege_list:privilege_list ',' privilege","privilege:SELECT opt_column_list","privilege:REFERENCES opt_column_list","privilege:CREATE opt_column_list","privilege:ALTER SYSTEM_P","privilege:ColId opt_column_list","parameter_name_list:parameter_name","parameter_name_list:parameter_name_list ',' parameter_name",
    "parameter_name:ColId","parameter_name:parameter_name '.' ColId","privilege_target:qualified_name_list","privilege_target:TABLE qualified_name_list","privilege_target:SEQUENCE qualified_name_list","privilege_target:FOREIGN DATA_P WRAPPER name_list","privilege_target:FOREIGN SERVER name_list","privilege_target:FUNCTION function_with_argtypes_list",
    "privilege_target:PROCEDURE function_with_argtypes_list","privilege_target:ROUTINE function_with_argtypes_list","privilege_target:DATABASE name_list","privilege_target:DOMAIN_P any_name_list","privilege_target:LANGUAGE name_list","privilege_target:LARGE_P OBJECT_P NumericOnly_list","privilege_target:PARAMETER parameter_name_list","privilege_target:SCHEMA name_list",
    "privilege_target:TABLESPACE name_list","privilege_target:TYPE_P any_name_list","privilege_target:ALL TABLES IN_P SCHEMA name_list","privilege_target:ALL SEQUENCES IN_P SCHEMA name_list","privilege_target:ALL FUNCTIONS IN_P SCHEMA name_list","privilege_target:ALL PROCEDURES IN_P SCHEMA name_list","privilege_target:ALL ROUTINES IN_P SCHEMA name_list","grantee_list:grantee",
    "grantee_list:grantee_list ',' grantee","grantee:RoleSpec","grantee:GROUP_P RoleSpec","opt_grant_grant_option:WITH GRANT OPTION","opt_grant_grant_option: /* EMPTY */","GrantRoleStmt:GRANT privilege_list TO role_list opt_granted_by","GrantRoleStmt:GRANT privilege_list TO role_list WITH grant_role_opt_list opt_granted_by","RevokeRoleStmt:REVOKE privilege_list FROM role_list opt_granted_by opt_drop_behavior",
    "RevokeRoleStmt:REVOKE ColId OPTION FOR privilege_list FROM role_list opt_granted_by opt_drop_behavior","grant_role_opt_list:grant_role_opt_list ',' grant_role_opt","grant_role_opt_list:grant_role_opt","grant_role_opt:ColLabel grant_role_opt_value","grant_role_opt_value:OPTION","grant_role_opt_value:TRUE_P","grant_role_opt_value:FALSE_P","opt_granted_by:GRANTED BY RoleSpec",
    "opt_granted_by: /* EMPTY */","AlterDefaultPrivilegesStmt:ALTER DEFAULT PRIVILEGES DefACLOptionList DefACLAction","DefACLOptionList:DefACLOptionList DefACLOption","DefACLOptionList: /* EMPTY */","DefACLOption:IN_P SCHEMA name_list","DefACLOption:FOR ROLE role_list","DefACLOption:FOR USER role_list","DefACLAction:GRANT privileges ON defacl_privilege_target TO grantee_list opt_grant_grant_option",
    "DefACLAction:REVOKE privileges ON defacl_privilege_target FROM grantee_list opt_drop_behavior","DefACLAction:REVOKE GRANT OPTION FOR privileges ON defacl_privilege_target FROM grantee_list opt_drop_behavior","defacl_privilege_target:TABLES","defacl_privilege_target:FUNCTIONS","defacl_privilege_target:ROUTINES","defacl_privilege_target:SEQUENCES","defacl_privilege_target:TYPES_P","defacl_privilege_target:SCHEMAS",
    "IndexStmt:CREATE opt_unique INDEX opt_concurrently opt_single_name ON relation_expr access_method_clause '(' index_params ')' opt_include opt_unique_null_treatment opt_reloptions OptTableSpace where_clause","IndexStmt:CREATE opt_unique INDEX opt_concurrently IF_P NOT EXISTS name ON relation_expr access_method_clause '(' index_params ')' opt_include opt_unique_null_treatment opt_reloptions OptTableSpace where_clause","opt_unique:UNIQUE","opt_unique: /* EMPTY */","access_method_clause:USING name","access_method_clause: /* EMPTY */","index_params:index_elem","index_params:index_params ',' index_elem",
    "index_elem_options:opt_collate opt_qualified_name opt_asc_desc opt_nulls_order","index_elem_options:opt_collate any_name reloptions opt_asc_desc opt_nulls_order","index_elem:ColId index_elem_options","index_elem:func_expr_windowless index_elem_options","index_elem:'(' a_expr ')' index_elem_options","opt_include:INCLUDE '(' index_including_params ')'","opt_include: /* EMPTY */","index_including_params:index_elem",
    "index_including_params:index_including_params ',' index_elem","opt_collate:COLLATE any_name","opt_collate: /* EMPTY */","opt_asc_desc:ASC","opt_asc_desc:DESC","opt_asc_desc: /* EMPTY */","opt_nulls_order:NULLS_LA FIRST_P","opt_nulls_order:NULLS_LA LAST_P",
    "opt_nulls_order: /* EMPTY */","CreateFunctionStmt:CREATE opt_or_replace FUNCTION func_name func_args_with_defaults RETURNS func_return opt_createfunc_opt_list opt_routine_body","CreateFunctionStmt:CREATE opt_or_replace FUNCTION func_name func_args_with_defaults RETURNS TABLE '(' table_func_column_list ')' opt_createfunc_opt_list opt_routine_body","CreateFunctionStmt:CREATE opt_or_replace FUNCTION func_name func_args_with_defaults opt_createfunc_opt_list opt_routine_body","CreateFunctionStmt:CREATE opt_or_replace PROCEDURE func_name func_args_with_defaults opt_createfunc_opt_list opt_routine_body","opt_or_replace:OR REPLACE","opt_or_replace: /* EMPTY */","func_args:'(' func_args_list ')'",
    "func_args:'(' ')'","func_args_list:func_arg","func_args_list:func_args_list ',' func_arg","function_with_argtypes_list:function_with_argtypes","function_with_argtypes_list:function_with_argtypes_list ',' function_with_argtypes","function_with_argtypes:func_name func_args","function_with_argtypes:type_func_name_keyword","function_with_argtypes:ColId",
    "function_with_argtypes:ColId indirection","func_args_with_defaults:'(' func_args_with_defaults_list ')'","func_args_with_defaults:'(' ')'","func_args_with_defaults_list:func_arg_with_default","func_args_with_defaults_list:func_args_with_defaults_list ',' func_arg_with_default","func_arg:arg_class param_name func_type","func_arg:param_name arg_class func_type","func_arg:param_name func_type",
    "func_arg:arg_class func_type","func_arg:func_type","arg_class:IN_P","arg_class:OUT_P","arg_class:INOUT","arg_class:IN_P OUT_P","arg_class:VARIADIC","param_name:type_function_name",
    "func_return:func_type","func_type:Typename","func_type:type_function_name attrs '%' TYPE_P","func_type:SETOF type_function_name attrs '%' TYPE_P","func_arg_with_default:func_arg","func_arg_with_default:func_arg DEFAULT a_expr","func_arg_with_default:func_arg '=' a_expr","aggr_arg:func_arg",
    "aggr_args:'(' '*' ')'","aggr_args:'(' aggr_args_list ')'","aggr_args:'(' ORDER BY aggr_args_list ')'","aggr_args:'(' aggr_args_list ORDER BY aggr_args_list ')'","aggr_args_list:aggr_arg","aggr_args_list:aggr_args_list ',' aggr_arg","aggregate_with_argtypes:func_name aggr_args","aggregate_with_argtypes_list:aggregate_with_argtypes",
    "aggregate_with_argtypes_list:aggregate_with_argtypes_list ',' aggregate_with_argtypes","opt_createfunc_opt_list:createfunc_opt_list","opt_createfunc_opt_list: /* EMPTY */","createfunc_opt_list:createfunc_opt_item","createfunc_opt_list:createfunc_opt_list createfunc_opt_item","common_func_opt_item:CALLED ON NULL_P INPUT_P","common_func_opt_item:RETURNS NULL_P ON NULL_P INPUT_P","common_func_opt_item:STRICT_P",
    "common_func_opt_item:IMMUTABLE","common_func_opt_item:STABLE","common_func_opt_item:VOLATILE","common_func_opt_item:EXTERNAL SECURITY DEFINER","common_func_opt_item:EXTERNAL SECURITY INVOKER","common_func_opt_item:SECURITY DEFINER","common_func_opt_item:SECURITY INVOKER","common_func_opt_item:LEAKPROOF",
    "common_func_opt_item:NOT LEAKPROOF","common_func_opt_item:COST NumericOnly","common_func_opt_item:ROWS NumericOnly","common_func_opt_item:SUPPORT any_name","common_func_opt_item:FunctionSetResetClause","common_func_opt_item:PARALLEL ColId","createfunc_opt_item:AS func_as","createfunc_opt_item:LANGUAGE NonReservedWord_or_Sconst",
    "createfunc_opt_item:TRANSFORM transform_type_list","createfunc_opt_item:WINDOW","createfunc_opt_item:common_func_opt_item","func_as:Sconst","func_as:Sconst ',' Sconst","ReturnStmt:RETURN a_expr","opt_routine_body:ReturnStmt","opt_routine_body:BEGIN_P ATOMIC routine_body_stmt_list END_P",
    "opt_routine_body: /* EMPTY */","routine_body_stmt_list:routine_body_stmt_list routine_body_stmt ';'","routine_body_stmt_list: /* EMPTY */","routine_body_stmt:stmt","routine_body_stmt:ReturnStmt","transform_type_list:FOR TYPE_P Typename","transform_type_list:transform_type_list ',' FOR TYPE_P Typename","opt_definition:WITH definition",
    "opt_definition: /* EMPTY */","table_func_column:param_name func_type","table_func_column_list:table_func_column","table_func_column_list:table_func_column_list ',' table_func_column","AlterFunctionStmt:ALTER FUNCTION function_with_argtypes alterfunc_opt_list opt_restrict","AlterFunctionStmt:ALTER PROCEDURE function_with_argtypes alterfunc_opt_list opt_restrict","AlterFunctionStmt:ALTER ROUTINE function_with_argtypes alterfunc_opt_list opt_restrict","alterfunc_opt_list:common_func_opt_item",
    "alterfunc_opt_list:alterfunc_opt_list common_func_opt_item","opt_restrict:RESTRICT","opt_restrict: /* EMPTY */","RemoveFuncStmt:DROP FUNCTION function_with_argtypes_list opt_drop_behavior","RemoveFuncStmt:DROP FUNCTION IF_P EXISTS function_with_argtypes_list opt_drop_behavior","RemoveFuncStmt:DROP PROCEDURE function_with_argtypes_list opt_drop_behavior","RemoveFuncStmt:DROP PROCEDURE IF_P EXISTS function_with_argtypes_list opt_drop_behavior","RemoveFuncStmt:DROP ROUTINE function_with_argtypes_list opt_drop_behavior",
    "RemoveFuncStmt:DROP ROUTINE IF_P EXISTS function_with_argtypes_list opt_drop_behavior","RemoveAggrStmt:DROP AGGREGATE aggregate_with_argtypes_list opt_drop_behavior","RemoveAggrStmt:DROP AGGREGATE IF_P EXISTS aggregate_with_argtypes_list opt_drop_behavior","RemoveOperStmt:DROP OPERATOR operator_with_argtypes_list opt_drop_behavior","RemoveOperStmt:DROP OPERATOR IF_P EXISTS operator_with_argtypes_list opt_drop_behavior","oper_argtypes:'(' Typename ')'","oper_argtypes:'(' Typename ',' Typename ')'","oper_argtypes:'(' NONE ',' Typename ')'",
    "oper_argtypes:'(' Typename ',' NONE ')'","any_operator:all_Op","any_operator:ColId '.' any_operator","operator_with_argtypes_list:operator_with_argtypes","operator_with_argtypes_list:operator_with_argtypes_list ',' operator_with_argtypes","operator_with_argtypes:any_operator oper_argtypes","DoStmt:DO dostmt_opt_list","dostmt_opt_list:dostmt_opt_item",
    "dostmt_opt_list:dostmt_opt_list dostmt_opt_item","dostmt_opt_item:Sconst","dostmt_opt_item:LANGUAGE NonReservedWord_or_Sconst","CreateCastStmt:CREATE CAST '(' Typename AS Typename ')' WITH FUNCTION function_with_argtypes cast_context","CreateCastStmt:CREATE CAST '(' Typename AS Typename ')' WITHOUT FUNCTION cast_context","CreateCastStmt:CREATE CAST '(' Typename AS Typename ')' WITH INOUT cast_context","cast_context:AS IMPLICIT_P","cast_context:AS ASSIGNMENT",
    "cast_context: /* EMPTY */","DropCastStmt:DROP CAST opt_if_exists '(' Typename AS Typename ')' opt_drop_behavior","opt_if_exists:IF_P EXISTS","opt_if_exists: /* EMPTY */","CreateTransformStmt:CREATE opt_or_replace TRANSFORM FOR Typename LANGUAGE name '(' transform_element_list ')'","transform_element_list:FROM SQL_P WITH FUNCTION function_with_argtypes ',' TO SQL_P WITH FUNCTION function_with_argtypes","transform_element_list:TO SQL_P WITH FUNCTION function_with_argtypes ',' FROM SQL_P WITH FUNCTION function_with_argtypes","transform_element_list:FROM SQL_P WITH FUNCTION function_with_argtypes",
    "transform_element_list:TO SQL_P WITH FUNCTION function_with_argtypes","DropTransformStmt:DROP TRANSFORM opt_if_exists FOR Typename LANGUAGE name opt_drop_behavior","ReindexStmt:REINDEX opt_reindex_option_list reindex_target_relation opt_concurrently qualified_name","ReindexStmt:REINDEX opt_reindex_option_list SCHEMA opt_concurrently name","ReindexStmt:REINDEX opt_reindex_option_list reindex_target_all opt_concurrently opt_single_name","reindex_target_relation:INDEX","reindex_target_relation:TABLE","reindex_target_all:SYSTEM_P",
    "reindex_target_all:DATABASE","opt_reindex_option_list:'(' utility_option_list ')'","opt_reindex_option_list: /* EMPTY */","AlterTblSpcStmt:ALTER TABLESPACE name SET reloptions","AlterTblSpcStmt:ALTER TABLESPACE name RESET reloptions","RenameStmt:ALTER AGGREGATE aggregate_with_argtypes RENAME TO name","RenameStmt:ALTER COLLATION any_name RENAME TO name","RenameStmt:ALTER CONVERSION_P any_name RENAME TO name",
    "RenameStmt:ALTER DATABASE name RENAME TO name","RenameStmt:ALTER DOMAIN_P any_name RENAME TO name","RenameStmt:ALTER DOMAIN_P any_name RENAME CONSTRAINT name TO name","RenameStmt:ALTER FOREIGN DATA_P WRAPPER name RENAME TO name","RenameStmt:ALTER FUNCTION function_with_argtypes RENAME TO name","RenameStmt:ALTER GROUP_P RoleId RENAME TO RoleId","RenameStmt:ALTER opt_procedural LANGUAGE name RENAME TO name","RenameStmt:ALTER OPERATOR CLASS any_name USING name RENAME TO name",
    "RenameStmt:ALTER OPERATOR FAMILY any_name USING name RENAME TO name","RenameStmt:ALTER POLICY name ON qualified_name RENAME TO name","RenameStmt:ALTER POLICY IF_P EXISTS name ON qualified_name RENAME TO name","RenameStmt:ALTER PROCEDURE function_with_argtypes RENAME TO name","RenameStmt:ALTER PUBLICATION name RENAME TO name","RenameStmt:ALTER ROUTINE function_with_argtypes RENAME TO name","RenameStmt:ALTER SCHEMA name RENAME TO name","RenameStmt:ALTER SERVER name RENAME TO name",
    "RenameStmt:ALTER SUBSCRIPTION name RENAME TO name","RenameStmt:ALTER TABLE relation_expr RENAME TO name","RenameStmt:ALTER TABLE IF_P EXISTS relation_expr RENAME TO name","RenameStmt:ALTER SEQUENCE qualified_name RENAME TO name","RenameStmt:ALTER SEQUENCE IF_P EXISTS qualified_name RENAME TO name","RenameStmt:ALTER VIEW qualified_name RENAME TO name","RenameStmt:ALTER VIEW IF_P EXISTS qualified_name RENAME TO name","RenameStmt:ALTER MATERIALIZED VIEW qualified_name RENAME TO name",
    "RenameStmt:ALTER MATERIALIZED VIEW IF_P EXISTS qualified_name RENAME TO name","RenameStmt:ALTER INDEX qualified_name RENAME TO name","RenameStmt:ALTER INDEX IF_P EXISTS qualified_name RENAME TO name","RenameStmt:ALTER FOREIGN TABLE relation_expr RENAME TO name","RenameStmt:ALTER FOREIGN TABLE IF_P EXISTS relation_expr RENAME TO name","RenameStmt:ALTER TABLE relation_expr RENAME opt_column name TO name","RenameStmt:ALTER TABLE IF_P EXISTS relation_expr RENAME opt_column name TO name","RenameStmt:ALTER VIEW qualified_name RENAME opt_column name TO name",
    "RenameStmt:ALTER VIEW IF_P EXISTS qualified_name RENAME opt_column name TO name","RenameStmt:ALTER MATERIALIZED VIEW qualified_name RENAME opt_column name TO name","RenameStmt:ALTER MATERIALIZED VIEW IF_P EXISTS qualified_name RENAME opt_column name TO name","RenameStmt:ALTER TABLE relation_expr RENAME CONSTRAINT name TO name","RenameStmt:ALTER TABLE IF_P EXISTS relation_expr RENAME CONSTRAINT name TO name","RenameStmt:ALTER FOREIGN TABLE relation_expr RENAME opt_column name TO name","RenameStmt:ALTER FOREIGN TABLE IF_P EXISTS relation_expr RENAME opt_column name TO name","RenameStmt:ALTER RULE name ON qualified_name RENAME TO name",
    "RenameStmt:ALTER TRIGGER name ON qualified_name RENAME TO name","RenameStmt:ALTER EVENT TRIGGER name RENAME TO name","RenameStmt:ALTER ROLE RoleId RENAME TO RoleId","RenameStmt:ALTER USER RoleId RENAME TO RoleId","RenameStmt:ALTER TABLESPACE name RENAME TO name","RenameStmt:ALTER STATISTICS any_name RENAME TO name","RenameStmt:ALTER TEXT_P SEARCH PARSER any_name RENAME TO name","RenameStmt:ALTER TEXT_P SEARCH DICTIONARY any_name RENAME TO name",
    "RenameStmt:ALTER TEXT_P SEARCH TEMPLATE any_name RENAME TO name","RenameStmt:ALTER TEXT_P SEARCH CONFIGURATION any_name RENAME TO name","RenameStmt:ALTER TYPE_P any_name RENAME TO name","RenameStmt:ALTER TYPE_P any_name RENAME ATTRIBUTE name TO name opt_drop_behavior","opt_column:COLUMN","opt_column: /* EMPTY */","opt_set_data:SET DATA_P","opt_set_data: /* EMPTY */",
    "AlterObjectDependsStmt:ALTER FUNCTION function_with_argtypes opt_no DEPENDS ON EXTENSION name","AlterObjectDependsStmt:ALTER PROCEDURE function_with_argtypes opt_no DEPENDS ON EXTENSION name","AlterObjectDependsStmt:ALTER ROUTINE function_with_argtypes opt_no DEPENDS ON EXTENSION name","AlterObjectDependsStmt:ALTER TRIGGER name ON qualified_name opt_no DEPENDS ON EXTENSION name","AlterObjectDependsStmt:ALTER MATERIALIZED VIEW qualified_name opt_no DEPENDS ON EXTENSION name","AlterObjectDependsStmt:ALTER INDEX qualified_name opt_no DEPENDS ON EXTENSION name","opt_no:NO","opt_no: /* EMPTY */",
    "AlterObjectSchemaStmt:ALTER AGGREGATE aggregate_with_argtypes SET SCHEMA name","AlterObjectSchemaStmt:ALTER COLLATION any_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER CONVERSION_P any_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER DOMAIN_P any_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER EXTENSION name SET SCHEMA name","AlterObjectSchemaStmt:ALTER FUNCTION function_with_argtypes SET SCHEMA name","AlterObjectSchemaStmt:ALTER OPERATOR operator_with_argtypes SET SCHEMA name","AlterObjectSchemaStmt:ALTER OPERATOR CLASS any_name USING name SET SCHEMA name",
    "AlterObjectSchemaStmt:ALTER OPERATOR FAMILY any_name USING name SET SCHEMA name","AlterObjectSchemaStmt:ALTER PROCEDURE function_with_argtypes SET SCHEMA name","AlterObjectSchemaStmt:ALTER ROUTINE function_with_argtypes SET SCHEMA name","AlterObjectSchemaStmt:ALTER TABLE relation_expr SET SCHEMA name","AlterObjectSchemaStmt:ALTER TABLE IF_P EXISTS relation_expr SET SCHEMA name","AlterObjectSchemaStmt:ALTER STATISTICS any_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER TEXT_P SEARCH PARSER any_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER TEXT_P SEARCH DICTIONARY any_name SET SCHEMA name",
    "AlterObjectSchemaStmt:ALTER TEXT_P SEARCH TEMPLATE any_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER TEXT_P SEARCH CONFIGURATION any_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER SEQUENCE qualified_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER SEQUENCE IF_P EXISTS qualified_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER VIEW qualified_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER VIEW IF_P EXISTS qualified_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER MATERIALIZED VIEW qualified_name SET SCHEMA name","AlterObjectSchemaStmt:ALTER MATERIALIZED VIEW IF_P EXISTS qualified_name SET SCHEMA name",
    "AlterObjectSchemaStmt:ALTER FOREIGN TABLE relation_expr SET SCHEMA name","AlterObjectSchemaStmt:ALTER FOREIGN TABLE IF_P EXISTS relation_expr SET SCHEMA name","AlterObjectSchemaStmt:ALTER TYPE_P any_name SET SCHEMA name","AlterOperatorStmt:ALTER OPERATOR operator_with_argtypes SET '(' operator_def_list ')'","operator_def_list:operator_def_elem","operator_def_list:operator_def_list ',' operator_def_elem","operator_def_elem:ColLabel '=' NONE","operator_def_elem:ColLabel '=' operator_def_arg",
    "operator_def_arg:func_type","operator_def_arg:reserved_keyword","operator_def_arg:qual_all_Op","operator_def_arg:NumericOnly","operator_def_arg:Sconst","AlterTypeStmt:ALTER TYPE_P any_name SET '(' operator_def_list ')'","AlterOwnerStmt:ALTER AGGREGATE aggregate_with_argtypes OWNER TO RoleSpec","AlterOwnerStmt:ALTER COLLATION any_name OWNER TO RoleSpec",
    "AlterOwnerStmt:ALTER CONVERSION_P any_name OWNER TO RoleSpec","AlterOwnerStmt:ALTER DATABASE name OWNER TO RoleSpec","AlterOwnerStmt:ALTER DOMAIN_P any_name OWNER TO RoleSpec","AlterOwnerStmt:ALTER FUNCTION function_with_argtypes OWNER TO RoleSpec","AlterOwnerStmt:ALTER opt_procedural LANGUAGE name OWNER TO RoleSpec","AlterOwnerStmt:ALTER LARGE_P OBJECT_P NumericOnly OWNER TO RoleSpec","AlterOwnerStmt:ALTER OPERATOR operator_with_argtypes OWNER TO RoleSpec","AlterOwnerStmt:ALTER OPERATOR CLASS any_name USING name OWNER TO RoleSpec",
    "AlterOwnerStmt:ALTER OPERATOR FAMILY any_name USING name OWNER TO RoleSpec","AlterOwnerStmt:ALTER PROCEDURE function_with_argtypes OWNER TO RoleSpec","AlterOwnerStmt:ALTER ROUTINE function_with_argtypes OWNER TO RoleSpec","AlterOwnerStmt:ALTER SCHEMA name OWNER TO RoleSpec","AlterOwnerStmt:ALTER TYPE_P any_name OWNER TO RoleSpec","AlterOwnerStmt:ALTER TABLESPACE name OWNER TO RoleSpec","AlterOwnerStmt:ALTER STATISTICS any_name OWNER TO RoleSpec","AlterOwnerStmt:ALTER TEXT_P SEARCH DICTIONARY any_name OWNER TO RoleSpec",
    "AlterOwnerStmt:ALTER TEXT_P SEARCH CONFIGURATION any_name OWNER TO RoleSpec","AlterOwnerStmt:ALTER FOREIGN DATA_P WRAPPER name OWNER TO RoleSpec","AlterOwnerStmt:ALTER SERVER name OWNER TO RoleSpec","AlterOwnerStmt:ALTER EVENT TRIGGER name OWNER TO RoleSpec","AlterOwnerStmt:ALTER PUBLICATION name OWNER TO RoleSpec","AlterOwnerStmt:ALTER SUBSCRIPTION name OWNER TO RoleSpec","CreatePublicationStmt:CREATE PUBLICATION name opt_definition","CreatePublicationStmt:CREATE PUBLICATION name FOR ALL TABLES opt_definition",
    "CreatePublicationStmt:CREATE PUBLICATION name FOR pub_obj_list opt_definition","PublicationObjSpec:TABLE relation_expr opt_column_list OptWhereClause","PublicationObjSpec:TABLES IN_P SCHEMA ColId","PublicationObjSpec:TABLES IN_P SCHEMA CURRENT_SCHEMA","PublicationObjSpec:ColId opt_column_list OptWhereClause","PublicationObjSpec:ColId indirection opt_column_list OptWhereClause","PublicationObjSpec:extended_relation_expr opt_column_list OptWhereClause","PublicationObjSpec:CURRENT_SCHEMA",
    "pub_obj_list:PublicationObjSpec","pub_obj_list:pub_obj_list ',' PublicationObjSpec","AlterPublicationStmt:ALTER PUBLICATION name SET definition","AlterPublicationStmt:ALTER PUBLICATION name ADD_P pub_obj_list","AlterPublicationStmt:ALTER PUBLICATION name SET pub_obj_list","AlterPublicationStmt:ALTER PUBLICATION name DROP pub_obj_list","CreateSubscriptionStmt:CREATE SUBSCRIPTION name CONNECTION Sconst PUBLICATION name_list opt_definition","AlterSubscriptionStmt:ALTER SUBSCRIPTION name SET definition",
    "AlterSubscriptionStmt:ALTER SUBSCRIPTION name CONNECTION Sconst","AlterSubscriptionStmt:ALTER SUBSCRIPTION name REFRESH PUBLICATION opt_definition","AlterSubscriptionStmt:ALTER SUBSCRIPTION name ADD_P PUBLICATION name_list opt_definition","AlterSubscriptionStmt:ALTER SUBSCRIPTION name DROP PUBLICATION name_list opt_definition","AlterSubscriptionStmt:ALTER SUBSCRIPTION name SET PUBLICATION name_list opt_definition","AlterSubscriptionStmt:ALTER SUBSCRIPTION name ENABLE_P","AlterSubscriptionStmt:ALTER SUBSCRIPTION name DISABLE_P","AlterSubscriptionStmt:ALTER SUBSCRIPTION name SKIP definition",
    "DropSubscriptionStmt:DROP SUBSCRIPTION name opt_drop_behavior","DropSubscriptionStmt:DROP SUBSCRIPTION IF_P EXISTS name opt_drop_behavior","RuleStmt:CREATE opt_or_replace RULE name AS ON event TO qualified_name where_clause DO opt_instead RuleActionList","RuleActionList:NOTHING","RuleActionList:RuleActionStmt","RuleActionList:'(' RuleActionMulti ')'","RuleActionMulti:RuleActionMulti ';' RuleActionStmtOrEmpty","RuleActionMulti:RuleActionStmtOrEmpty",
    "RuleActionStmt:SelectStmt","RuleActionStmt:InsertStmt","RuleActionStmt:UpdateStmt","RuleActionStmt:DeleteStmt","RuleActionStmt:NotifyStmt","RuleActionStmtOrEmpty:RuleActionStmt","RuleActionStmtOrEmpty: /* EMPTY */","event:SELECT",
    "event:UPDATE","event:DELETE_P","event:INSERT","opt_instead:INSTEAD","opt_instead:ALSO","opt_instead: /* EMPTY */","NotifyStmt:NOTIFY ColId notify_payload","notify_payload:',' Sconst",
    "notify_payload: /* EMPTY */","ListenStmt:LISTEN ColId","UnlistenStmt:UNLISTEN ColId","UnlistenStmt:UNLISTEN '*'","TransactionStmt:ABORT_P opt_transaction opt_transaction_chain","TransactionStmt:START TRANSACTION transaction_mode_list_or_empty","TransactionStmt:COMMIT opt_transaction opt_transaction_chain","TransactionStmt:ROLLBACK opt_transaction opt_transaction_chain",
    "TransactionStmt:SAVEPOINT ColId","TransactionStmt:RELEASE SAVEPOINT ColId","TransactionStmt:RELEASE ColId","TransactionStmt:ROLLBACK opt_transaction TO SAVEPOINT ColId","TransactionStmt:ROLLBACK opt_transaction TO ColId","TransactionStmt:PREPARE TRANSACTION Sconst","TransactionStmt:COMMIT PREPARED Sconst","TransactionStmt:ROLLBACK PREPARED Sconst",
    "TransactionStmtLegacy:BEGIN_P opt_transaction transaction_mode_list_or_empty","TransactionStmtLegacy:END_P opt_transaction opt_transaction_chain","opt_transaction:WORK","opt_transaction:TRANSACTION","opt_transaction: /* EMPTY */","transaction_mode_item:ISOLATION LEVEL iso_level","transaction_mode_item:READ ONLY","transaction_mode_item:READ WRITE",
    "transaction_mode_item:DEFERRABLE","transaction_mode_item:NOT DEFERRABLE","transaction_mode_list:transaction_mode_item","transaction_mode_list:transaction_mode_list ',' transaction_mode_item","transaction_mode_list:transaction_mode_list transaction_mode_item","transaction_mode_list_or_empty:transaction_mode_list","transaction_mode_list_or_empty: /* EMPTY */","opt_transaction_chain:AND CHAIN",
    "opt_transaction_chain:AND NO CHAIN","opt_transaction_chain: /* EMPTY */","ViewStmt:CREATE OptTemp VIEW qualified_name opt_column_list opt_reloptions AS SelectStmt opt_check_option","ViewStmt:CREATE OR REPLACE OptTemp VIEW qualified_name opt_column_list opt_reloptions AS SelectStmt opt_check_option","ViewStmt:CREATE OptTemp RECURSIVE VIEW qualified_name '(' columnList ')' opt_reloptions AS SelectStmt opt_check_option","ViewStmt:CREATE OR REPLACE OptTemp RECURSIVE VIEW qualified_name '(' columnList ')' opt_reloptions AS SelectStmt opt_check_option","opt_check_option:WITH CHECK OPTION","opt_check_option:WITH CASCADED CHECK OPTION",
    "opt_check_option:WITH LOCAL CHECK OPTION","opt_check_option: /* EMPTY */","LoadStmt:LOAD file_name","CreatedbStmt:CREATE DATABASE name opt_with createdb_opt_list","createdb_opt_list:createdb_opt_items","createdb_opt_list: /* EMPTY */","createdb_opt_items:createdb_opt_item","createdb_opt_items:createdb_opt_items createdb_opt_item",
    "createdb_opt_item:createdb_opt_name opt_equal NumericOnly","createdb_opt_item:createdb_opt_name opt_equal opt_boolean_or_string","createdb_opt_item:createdb_opt_name opt_equal DEFAULT","createdb_opt_name:IDENT","createdb_opt_name:CONNECTION LIMIT","createdb_opt_name:ENCODING","createdb_opt_name:LOCATION","createdb_opt_name:OWNER",
    "createdb_opt_name:TABLESPACE","createdb_opt_name:TEMPLATE","opt_equal:'='","opt_equal: /* EMPTY */","AlterDatabaseStmt:ALTER DATABASE name WITH createdb_opt_list","AlterDatabaseStmt:ALTER DATABASE name createdb_opt_list","AlterDatabaseStmt:ALTER DATABASE name SET TABLESPACE name","AlterDatabaseStmt:ALTER DATABASE name REFRESH COLLATION VERSION_P",
    "AlterDatabaseSetStmt:ALTER DATABASE name SetResetClause","DropdbStmt:DROP DATABASE name","DropdbStmt:DROP DATABASE IF_P EXISTS name","DropdbStmt:DROP DATABASE name opt_with '(' drop_option_list ')'","DropdbStmt:DROP DATABASE IF_P EXISTS name opt_with '(' drop_option_list ')'","drop_option_list:drop_option","drop_option_list:drop_option_list ',' drop_option","drop_option:FORCE",
    "AlterCollationStmt:ALTER COLLATION any_name REFRESH VERSION_P","AlterSystemStmt:ALTER SYSTEM_P SET generic_set","AlterSystemStmt:ALTER SYSTEM_P RESET generic_reset","CreateDomainStmt:CREATE DOMAIN_P any_name opt_as Typename ColQualList","AlterDomainStmt:ALTER DOMAIN_P any_name alter_column_default","AlterDomainStmt:ALTER DOMAIN_P any_name DROP NOT NULL_P","AlterDomainStmt:ALTER DOMAIN_P any_name SET NOT NULL_P","AlterDomainStmt:ALTER DOMAIN_P any_name ADD_P TableConstraint",
    "AlterDomainStmt:ALTER DOMAIN_P any_name DROP CONSTRAINT name opt_drop_behavior","AlterDomainStmt:ALTER DOMAIN_P any_name DROP CONSTRAINT IF_P EXISTS name opt_drop_behavior","AlterDomainStmt:ALTER DOMAIN_P any_name VALIDATE CONSTRAINT name","opt_as:AS","opt_as: /* EMPTY */","AlterTSDictionaryStmt:ALTER TEXT_P SEARCH DICTIONARY any_name definition","AlterTSConfigurationStmt:ALTER TEXT_P SEARCH CONFIGURATION any_name ADD_P MAPPING FOR name_list any_with any_name_list","AlterTSConfigurationStmt:ALTER TEXT_P SEARCH CONFIGURATION any_name ALTER MAPPING FOR name_list any_with any_name_list",
    "AlterTSConfigurationStmt:ALTER TEXT_P SEARCH CONFIGURATION any_name ALTER MAPPING REPLACE any_name any_with any_name","AlterTSConfigurationStmt:ALTER TEXT_P SEARCH CONFIGURATION any_name ALTER MAPPING FOR name_list REPLACE any_name any_with any_name","AlterTSConfigurationStmt:ALTER TEXT_P SEARCH CONFIGURATION any_name DROP MAPPING FOR name_list","AlterTSConfigurationStmt:ALTER TEXT_P SEARCH CONFIGURATION any_name DROP MAPPING IF_P EXISTS FOR name_list","any_with:WITH","any_with:WITH_LA","CreateConversionStmt:CREATE opt_default CONVERSION_P any_name FOR Sconst TO Sconst FROM any_name","ClusterStmt:CLUSTER opt_verbose qualified_name cluster_index_specification",
    "ClusterStmt:CLUSTER '(' utility_option_list ')' qualified_name cluster_index_specification","ClusterStmt:CLUSTER opt_verbose","ClusterStmt:CLUSTER opt_verbose name ON qualified_name","cluster_index_specification:USING name","cluster_index_specification: /* EMPTY */","VacuumStmt:VACUUM opt_full opt_freeze opt_verbose opt_analyze opt_vacuum_relation_list","VacuumStmt:VACUUM '(' utility_option_list ')' opt_vacuum_relation_list","AnalyzeStmt:analyze_keyword opt_verbose opt_vacuum_relation_list",
    "AnalyzeStmt:analyze_keyword '(' utility_option_list ')' opt_vacuum_relation_list","utility_option_list:utility_option_elem","utility_option_list:utility_option_list ',' utility_option_elem","analyze_keyword:ANALYZE","analyze_keyword:ANALYSE","utility_option_elem:utility_option_name utility_option_arg","utility_option_name:NonReservedWord","utility_option_name:analyze_keyword",
    "utility_option_name:FORMAT_LA","utility_option_arg:opt_boolean_or_string","utility_option_arg:NumericOnly","utility_option_arg: /* EMPTY */","opt_analyze:analyze_keyword","opt_analyze: /* EMPTY */","opt_verbose:VERBOSE","opt_verbose: /* EMPTY */",
    "opt_full:FULL","opt_full: /* EMPTY */","opt_freeze:FREEZE","opt_freeze: /* EMPTY */","opt_name_list:'(' name_list ')'","opt_name_list: /* EMPTY */","vacuum_relation:qualified_name opt_name_list","vacuum_relation_list:vacuum_relation",
    "vacuum_relation_list:vacuum_relation_list ',' vacuum_relation","opt_vacuum_relation_list:vacuum_relation_list","opt_vacuum_relation_list: /* EMPTY */","ExplainStmt:EXPLAIN ExplainableStmt","ExplainStmt:EXPLAIN analyze_keyword opt_verbose ExplainableStmt","ExplainStmt:EXPLAIN VERBOSE ExplainableStmt","ExplainStmt:EXPLAIN '(' utility_option_list ')' ExplainableStmt","ExplainableStmt:SelectStmt",
    "ExplainableStmt:InsertStmt","ExplainableStmt:UpdateStmt","ExplainableStmt:DeleteStmt","ExplainableStmt:MergeStmt","ExplainableStmt:DeclareCursorStmt","ExplainableStmt:CreateAsStmt","ExplainableStmt:CreateMatViewStmt","ExplainableStmt:RefreshMatViewStmt",
    "ExplainableStmt:ExecuteStmt","PrepareStmt:PREPARE name prep_type_clause AS PreparableStmt","prep_type_clause:'(' type_list ')'","prep_type_clause: /* EMPTY */","PreparableStmt:SelectStmt","PreparableStmt:InsertStmt","PreparableStmt:UpdateStmt","PreparableStmt:DeleteStmt",
    "PreparableStmt:MergeStmt","ExecuteStmt:EXECUTE name execute_param_clause","ExecuteStmt:CREATE OptTemp TABLE create_as_target AS EXECUTE name execute_param_clause opt_with_data","ExecuteStmt:CREATE OptTemp TABLE IF_P NOT EXISTS create_as_target AS EXECUTE name execute_param_clause opt_with_data","execute_param_clause:'(' expr_list ')'","execute_param_clause: /* EMPTY */","DeallocateStmt:DEALLOCATE name","DeallocateStmt:DEALLOCATE PREPARE name",
    "DeallocateStmt:DEALLOCATE ALL","DeallocateStmt:DEALLOCATE PREPARE ALL","InsertStmt:opt_with_clause INSERT INTO insert_target insert_rest opt_on_conflict returning_clause","insert_target:qualified_name","insert_target:qualified_name AS ColId","insert_rest:SelectStmt","insert_rest:OVERRIDING override_kind VALUE_P SelectStmt","insert_rest:'(' insert_column_list ')' SelectStmt",
    "insert_rest:'(' insert_column_list ')' OVERRIDING override_kind VALUE_P SelectStmt","insert_rest:DEFAULT VALUES","override_kind:USER","override_kind:SYSTEM_P","insert_column_list:insert_column_item","insert_column_list:insert_column_list ',' insert_column_item","insert_column_item:ColId opt_indirection","opt_on_conflict:ON CONFLICT opt_conf_expr DO UPDATE SET set_clause_list where_clause",
    "opt_on_conflict:ON CONFLICT opt_conf_expr DO NOTHING","opt_on_conflict: /* EMPTY */","opt_conf_expr:'(' index_params ')' where_clause","opt_conf_expr:ON CONSTRAINT name","opt_conf_expr: /* EMPTY */","returning_clause:RETURNING target_list","returning_clause: /* EMPTY */","DeleteStmt:opt_with_clause DELETE_P FROM relation_expr_opt_alias using_clause where_or_current_clause returning_clause",
    "using_clause:USING from_list","using_clause: /* EMPTY */","LockStmt:LOCK_P opt_table relation_expr_list opt_lock opt_nowait","opt_lock:IN_P lock_type MODE","opt_lock: /* EMPTY */","lock_type:ACCESS SHARE","lock_type:ROW SHARE","lock_type:ROW EXCLUSIVE",
    "lock_type:SHARE UPDATE EXCLUSIVE","lock_type:SHARE","lock_type:SHARE ROW EXCLUSIVE","lock_type:EXCLUSIVE","lock_type:ACCESS EXCLUSIVE","opt_nowait:NOWAIT","opt_nowait: /* EMPTY */","opt_nowait_or_skip:NOWAIT",
    "opt_nowait_or_skip:SKIP LOCKED","opt_nowait_or_skip: /* EMPTY */","UpdateStmt:opt_with_clause UPDATE relation_expr_opt_alias SET set_clause_list from_clause where_or_current_clause returning_clause","set_clause_list:set_clause","set_clause_list:set_clause_list ',' set_clause","set_clause:set_target '=' a_expr","set_clause:'(' set_target_list ')' '=' a_expr","set_target:ColId opt_indirection",
    "set_target_list:set_target","set_target_list:set_target_list ',' set_target","MergeStmt:opt_with_clause MERGE INTO relation_expr_opt_alias USING table_ref ON a_expr merge_when_list","merge_when_list:merge_when_clause","merge_when_list:merge_when_list merge_when_clause","merge_when_clause:WHEN MATCHED opt_merge_when_condition THEN merge_update","merge_when_clause:WHEN MATCHED opt_merge_when_condition THEN merge_delete","merge_when_clause:WHEN NOT MATCHED opt_merge_when_condition THEN merge_insert",
    "merge_when_clause:WHEN MATCHED opt_merge_when_condition THEN DO NOTHING","merge_when_clause:WHEN NOT MATCHED opt_merge_when_condition THEN DO NOTHING","opt_merge_when_condition:AND a_expr","opt_merge_when_condition: /* EMPTY */","merge_update:UPDATE SET set_clause_list","merge_delete:DELETE_P","merge_insert:INSERT merge_values_clause","merge_insert:INSERT OVERRIDING override_kind VALUE_P merge_values_clause",
    "merge_insert:INSERT '(' insert_column_list ')' merge_values_clause","merge_insert:INSERT '(' insert_column_list ')' OVERRIDING override_kind VALUE_P merge_values_clause","merge_insert:INSERT DEFAULT VALUES","merge_values_clause:VALUES '(' expr_list ')'","DeclareCursorStmt:DECLARE cursor_name cursor_options CURSOR opt_hold FOR SelectStmt","cursor_name:name","cursor_options: /* EMPTY */","cursor_options:cursor_options NO SCROLL",
    "cursor_options:cursor_options SCROLL","cursor_options:cursor_options BINARY","cursor_options:cursor_options ASENSITIVE","cursor_options:cursor_options INSENSITIVE","opt_hold: /* EMPTY */","opt_hold:WITH HOLD","opt_hold:WITHOUT HOLD","SelectStmt:select_no_parens",
    "SelectStmt:select_with_parens","select_with_parens:'(' select_no_parens ')'","select_with_parens:'(' select_with_parens ')'","select_no_parens:simple_select","select_no_parens:select_clause sort_clause","select_no_parens:select_clause opt_sort_clause for_locking_clause opt_select_limit","select_no_parens:select_clause opt_sort_clause select_limit opt_for_locking_clause","select_no_parens:with_clause select_clause",
    "select_no_parens:with_clause select_clause sort_clause","select_no_parens:with_clause select_clause opt_sort_clause for_locking_clause opt_select_limit","select_no_parens:with_clause select_clause opt_sort_clause select_limit opt_for_locking_clause","select_clause:simple_select","select_clause:select_with_parens","simple_select:SELECT opt_all_clause opt_target_list into_clause from_clause where_clause group_clause having_clause window_clause","simple_select:SELECT distinct_clause target_list into_clause from_clause where_clause group_clause having_clause window_clause","simple_select:values_clause",
    "simple_select:TABLE relation_expr","simple_select:select_clause UNION set_quantifier select_clause","simple_select:select_clause INTERSECT set_quantifier select_clause","simple_select:select_clause EXCEPT set_quantifier select_clause","with_clause:WITH cte_list","with_clause:WITH_LA cte_list","with_clause:WITH RECURSIVE cte_list","cte_list:common_table_expr",
    "cte_list:cte_list ',' common_table_expr","common_table_expr:name opt_name_list AS opt_materialized '(' PreparableStmt ')' opt_search_clause opt_cycle_clause","opt_materialized:MATERIALIZED","opt_materialized:NOT MATERIALIZED","opt_materialized: /* EMPTY */","opt_search_clause:SEARCH DEPTH FIRST_P BY columnList SET ColId","opt_search_clause:SEARCH BREADTH FIRST_P BY columnList SET ColId","opt_search_clause: /* EMPTY */",
    "opt_cycle_clause:CYCLE columnList SET ColId TO AexprConst DEFAULT AexprConst USING ColId","opt_cycle_clause:CYCLE columnList SET ColId USING ColId","opt_cycle_clause: /* EMPTY */","opt_with_clause:with_clause","opt_with_clause: /* EMPTY */","into_clause:INTO OptTempTableName","into_clause: /* EMPTY */","OptTempTableName:TEMPORARY opt_table qualified_name",
    "OptTempTableName:TEMP opt_table qualified_name","OptTempTableName:LOCAL TEMPORARY opt_table qualified_name","OptTempTableName:LOCAL TEMP opt_table qualified_name","OptTempTableName:GLOBAL TEMPORARY opt_table qualified_name","OptTempTableName:GLOBAL TEMP opt_table qualified_name","OptTempTableName:UNLOGGED opt_table qualified_name","OptTempTableName:TABLE qualified_name","OptTempTableName:qualified_name",
    "opt_table:TABLE","opt_table: /* EMPTY */","set_quantifier:ALL","set_quantifier:DISTINCT","set_quantifier: /* EMPTY */","distinct_clause:DISTINCT","distinct_clause:DISTINCT ON '(' expr_list ')'","opt_all_clause:ALL",
    "opt_all_clause: /* EMPTY */","opt_distinct_clause:distinct_clause","opt_distinct_clause:opt_all_clause","opt_sort_clause:sort_clause","opt_sort_clause: /* EMPTY */","sort_clause:ORDER BY sortby_list","sortby_list:sortby","sortby_list:sortby_list ',' sortby",
    "sortby:a_expr USING qual_all_Op opt_nulls_order","sortby:a_expr opt_asc_desc opt_nulls_order","select_limit:limit_clause offset_clause","select_limit:offset_clause limit_clause","select_limit:limit_clause","select_limit:offset_clause","opt_select_limit:select_limit","opt_select_limit: /* EMPTY */",
    "limit_clause:LIMIT select_limit_value","limit_clause:LIMIT select_limit_value ',' select_offset_value","limit_clause:FETCH first_or_next select_fetch_first_value row_or_rows ONLY","limit_clause:FETCH first_or_next select_fetch_first_value row_or_rows WITH TIES","limit_clause:FETCH first_or_next row_or_rows ONLY","limit_clause:FETCH first_or_next row_or_rows WITH TIES","offset_clause:OFFSET select_offset_value","offset_clause:OFFSET select_fetch_first_value row_or_rows",
    "select_limit_value:a_expr","select_limit_value:ALL","select_offset_value:a_expr","select_fetch_first_value:c_expr","select_fetch_first_value:'+' I_or_F_const","select_fetch_first_value:'-' I_or_F_const","I_or_F_const:Iconst","I_or_F_const:FCONST",
    "row_or_rows:ROW","row_or_rows:ROWS","first_or_next:FIRST_P","first_or_next:NEXT","group_clause:GROUP_P BY set_quantifier group_by_list","group_clause: /* EMPTY */","group_by_list:group_by_item","group_by_list:group_by_list ',' group_by_item",
    "group_by_item:a_expr","group_by_item:empty_grouping_set","group_by_item:cube_clause","group_by_item:rollup_clause","group_by_item:grouping_sets_clause","empty_grouping_set:'(' ')'","rollup_clause:ROLLUP '(' expr_list ')'","cube_clause:CUBE '(' expr_list ')'",
    "grouping_sets_clause:GROUPING SETS '(' group_by_list ')'","having_clause:HAVING a_expr","having_clause: /* EMPTY */","for_locking_clause:for_locking_items","for_locking_clause:FOR READ ONLY","opt_for_locking_clause:for_locking_clause","opt_for_locking_clause: /* EMPTY */","for_locking_items:for_locking_item",
    "for_locking_items:for_locking_items for_locking_item","for_locking_item:for_locking_strength locked_rels_list opt_nowait_or_skip","for_locking_strength:FOR UPDATE","for_locking_strength:FOR NO KEY UPDATE","for_locking_strength:FOR SHARE","for_locking_strength:FOR KEY SHARE","locked_rels_list:OF qualified_name_list","locked_rels_list: /* EMPTY */",
    "values_clause:VALUES '(' expr_list ')'","values_clause:values_clause ',' '(' expr_list ')'","from_clause:FROM from_list","from_clause: /* EMPTY */","from_list:table_ref","from_list:from_list ',' table_ref","table_ref:relation_expr opt_alias_clause","table_ref:relation_expr opt_alias_clause tablesample_clause",
    "table_ref:func_table func_alias_clause","table_ref:LATERAL_P func_table func_alias_clause","table_ref:xmltable opt_alias_clause","table_ref:LATERAL_P xmltable opt_alias_clause","table_ref:select_with_parens opt_alias_clause","table_ref:LATERAL_P select_with_parens opt_alias_clause","table_ref:joined_table","table_ref:'(' joined_table ')' alias_clause",
    "joined_table:'(' joined_table ')'","joined_table:table_ref CROSS JOIN table_ref","joined_table:table_ref join_type JOIN table_ref join_qual","joined_table:table_ref JOIN table_ref join_qual","joined_table:table_ref NATURAL join_type JOIN table_ref","joined_table:table_ref NATURAL JOIN table_ref","alias_clause:AS ColId '(' name_list ')'","alias_clause:AS ColId",
    "alias_clause:ColId '(' name_list ')'","alias_clause:ColId","opt_alias_clause:alias_clause","opt_alias_clause: /* EMPTY */","opt_alias_clause_for_join_using:AS ColId","opt_alias_clause_for_join_using: /* EMPTY */","func_alias_clause:alias_clause","func_alias_clause:AS '(' TableFuncElementList ')'",
    "func_alias_clause:AS ColId '(' TableFuncElementList ')'","func_alias_clause:ColId '(' TableFuncElementList ')'","func_alias_clause: /* EMPTY */","join_type:FULL opt_outer","join_type:LEFT opt_outer","join_type:RIGHT opt_outer","join_type:INNER_P","opt_outer:OUTER_P",
    "opt_outer: /* EMPTY */","join_qual:USING '(' name_list ')' opt_alias_clause_for_join_using","join_qual:ON a_expr","relation_expr:qualified_name","relation_expr:extended_relation_expr","extended_relation_expr:qualified_name '*'","extended_relation_expr:ONLY qualified_name","extended_relation_expr:ONLY '(' qualified_name ')'",
    "relation_expr_list:relation_expr","relation_expr_list:relation_expr_list ',' relation_expr","relation_expr_opt_alias:relation_expr","relation_expr_opt_alias:relation_expr ColId","relation_expr_opt_alias:relation_expr AS ColId","tablesample_clause:TABLESAMPLE func_name '(' expr_list ')' opt_repeatable_clause","opt_repeatable_clause:REPEATABLE '(' a_expr ')'","opt_repeatable_clause: /* EMPTY */",
    "func_table:func_expr_windowless opt_ordinality","func_table:ROWS FROM '(' rowsfrom_list ')' opt_ordinality","rowsfrom_item:func_expr_windowless opt_col_def_list","rowsfrom_list:rowsfrom_item","rowsfrom_list:rowsfrom_list ',' rowsfrom_item","opt_col_def_list:AS '(' TableFuncElementList ')'","opt_col_def_list: /* EMPTY */","opt_ordinality:WITH_LA ORDINALITY",
    "opt_ordinality: /* EMPTY */","where_clause:WHERE a_expr","where_clause: /* EMPTY */","where_or_current_clause:WHERE a_expr","where_or_current_clause:WHERE CURRENT_P OF cursor_name","where_or_current_clause: /* EMPTY */","OptTableFuncElementList:TableFuncElementList","OptTableFuncElementList: /* EMPTY */",
    "TableFuncElementList:TableFuncElement","TableFuncElementList:TableFuncElementList ',' TableFuncElement","TableFuncElement:ColId Typename opt_collate_clause","xmltable:XMLTABLE '(' c_expr xmlexists_argument COLUMNS xmltable_column_list ')'","xmltable:XMLTABLE '(' XMLNAMESPACES '(' xml_namespace_list ')' ',' c_expr xmlexists_argument COLUMNS xmltable_column_list ')'","xmltable_column_list:xmltable_column_el","xmltable_column_list:xmltable_column_list ',' xmltable_column_el","xmltable_column_el:ColId Typename",
    "xmltable_column_el:ColId Typename xmltable_column_option_list","xmltable_column_el:ColId FOR ORDINALITY","xmltable_column_option_list:xmltable_column_option_el","xmltable_column_option_list:xmltable_column_option_list xmltable_column_option_el","xmltable_column_option_el:IDENT b_expr","xmltable_column_option_el:DEFAULT b_expr","xmltable_column_option_el:NOT NULL_P","xmltable_column_option_el:NULL_P",
    "xml_namespace_list:xml_namespace_el","xml_namespace_list:xml_namespace_list ',' xml_namespace_el","xml_namespace_el:b_expr AS ColLabel","xml_namespace_el:DEFAULT b_expr","Typename:SimpleTypename opt_array_bounds","Typename:SETOF SimpleTypename opt_array_bounds","Typename:SimpleTypename ARRAY '[' Iconst ']'","Typename:SETOF SimpleTypename ARRAY '[' Iconst ']'",
    "Typename:SimpleTypename ARRAY","Typename:SETOF SimpleTypename ARRAY","opt_array_bounds:opt_array_bounds '[' ']'","opt_array_bounds:opt_array_bounds '[' Iconst ']'","opt_array_bounds: /* EMPTY */","SimpleTypename:GenericType","SimpleTypename:Numeric","SimpleTypename:Bit",
    "SimpleTypename:Character","SimpleTypename:ConstDatetime","SimpleTypename:ConstInterval opt_interval","SimpleTypename:ConstInterval '(' Iconst ')'","ConstTypename:Numeric","ConstTypename:ConstBit","ConstTypename:ConstCharacter","ConstTypename:ConstDatetime",
    "GenericType:type_function_name opt_type_modifiers","GenericType:type_function_name attrs opt_type_modifiers","opt_type_modifiers:'(' expr_list ')'","opt_type_modifiers: /* EMPTY */","Numeric:INT_P","Numeric:INTEGER","Numeric:SMALLINT","Numeric:BIGINT",
    "Numeric:REAL","Numeric:FLOAT_P opt_float","Numeric:DOUBLE_P PRECISION","Numeric:DECIMAL_P opt_type_modifiers","Numeric:DEC opt_type_modifiers","Numeric:NUMERIC opt_type_modifiers","Numeric:BOOLEAN_P","opt_float:'(' Iconst ')'",
    "opt_float: /* EMPTY */","Bit:BitWithLength","Bit:BitWithoutLength","ConstBit:BitWithLength","ConstBit:BitWithoutLength","BitWithLength:BIT opt_varying '(' expr_list ')'","BitWithoutLength:BIT opt_varying","Character:CharacterWithLength",
    "Character:CharacterWithoutLength","ConstCharacter:CharacterWithLength","ConstCharacter:CharacterWithoutLength","CharacterWithLength:character '(' Iconst ')'","CharacterWithoutLength:character","character:CHARACTER opt_varying","character:CHAR_P opt_varying","character:VARCHAR",
    "character:NATIONAL CHARACTER opt_varying","character:NATIONAL CHAR_P opt_varying","character:NCHAR opt_varying","opt_varying:VARYING","opt_varying: /* EMPTY */","ConstDatetime:TIMESTAMP '(' Iconst ')' opt_timezone","ConstDatetime:TIMESTAMP opt_timezone","ConstDatetime:TIME '(' Iconst ')' opt_timezone",
    "ConstDatetime:TIME opt_timezone","ConstInterval:INTERVAL","opt_timezone:WITH_LA TIME ZONE","opt_timezone:WITHOUT_LA TIME ZONE","opt_timezone: /* EMPTY */","opt_interval:YEAR_P","opt_interval:MONTH_P","opt_interval:DAY_P",
    "opt_interval:HOUR_P","opt_interval:MINUTE_P","opt_interval:interval_second","opt_interval:YEAR_P TO MONTH_P","opt_interval:DAY_P TO HOUR_P","opt_interval:DAY_P TO MINUTE_P","opt_interval:DAY_P TO interval_second","opt_interval:HOUR_P TO MINUTE_P",
    "opt_interval:HOUR_P TO interval_second","opt_interval:MINUTE_P TO interval_second","opt_interval: /* EMPTY */","interval_second:SECOND_P","interval_second:SECOND_P '(' Iconst ')'","a_expr:c_expr","a_expr:a_expr TYPECAST Typename","a_expr:a_expr COLLATE any_name",
    "a_expr:a_expr AT TIME ZONE a_expr","a_expr:'+' a_expr","a_expr:'-' a_expr","a_expr:a_expr '+' a_expr","a_expr:a_expr '-' a_expr","a_expr:a_expr '*' a_expr","a_expr:a_expr '/' a_expr","a_expr:a_expr '%' a_expr",
    "a_expr:a_expr '^' a_expr","a_expr:a_expr '<' a_expr","a_expr:a_expr '>' a_expr","a_expr:a_expr '=' a_expr","a_expr:a_expr LESS_EQUALS a_expr","a_expr:a_expr GREATER_EQUALS a_expr","a_expr:a_expr NOT_EQUALS a_expr","a_expr:a_expr qual_Op a_expr",
    "a_expr:qual_Op a_expr","a_expr:a_expr AND a_expr","a_expr:a_expr OR a_expr","a_expr:NOT a_expr","a_expr:NOT_LA a_expr","a_expr:a_expr LIKE a_expr","a_expr:a_expr LIKE a_expr ESCAPE a_expr","a_expr:a_expr NOT_LA LIKE a_expr",
    "a_expr:a_expr NOT_LA LIKE a_expr ESCAPE a_expr","a_expr:a_expr ILIKE a_expr","a_expr:a_expr ILIKE a_expr ESCAPE a_expr","a_expr:a_expr NOT_LA ILIKE a_expr","a_expr:a_expr NOT_LA ILIKE a_expr ESCAPE a_expr","a_expr:a_expr SIMILAR TO a_expr","a_expr:a_expr SIMILAR TO a_expr ESCAPE a_expr","a_expr:a_expr NOT_LA SIMILAR TO a_expr",
    "a_expr:a_expr NOT_LA SIMILAR TO a_expr ESCAPE a_expr","a_expr:a_expr IS NULL_P","a_expr:a_expr ISNULL","a_expr:a_expr IS NOT NULL_P","a_expr:a_expr NOTNULL","a_expr:row OVERLAPS row","a_expr:a_expr IS TRUE_P","a_expr:a_expr IS NOT TRUE_P",
    "a_expr:a_expr IS FALSE_P","a_expr:a_expr IS NOT FALSE_P","a_expr:a_expr IS UNKNOWN","a_expr:a_expr IS NOT UNKNOWN","a_expr:a_expr IS DISTINCT FROM a_expr","a_expr:a_expr IS NOT DISTINCT FROM a_expr","a_expr:a_expr BETWEEN opt_asymmetric b_expr AND a_expr","a_expr:a_expr NOT_LA BETWEEN opt_asymmetric b_expr AND a_expr",
    "a_expr:a_expr BETWEEN SYMMETRIC b_expr AND a_expr","a_expr:a_expr NOT_LA BETWEEN SYMMETRIC b_expr AND a_expr","a_expr:a_expr IN_P in_expr","a_expr:a_expr NOT_LA IN_P in_expr","a_expr:a_expr subquery_Op sub_type select_with_parens","a_expr:a_expr subquery_Op sub_type '(' a_expr ')'","a_expr:UNIQUE opt_unique_null_treatment select_with_parens","a_expr:a_expr IS DOCUMENT_P",
    "a_expr:a_expr IS NOT DOCUMENT_P","a_expr:a_expr IS NORMALIZED","a_expr:a_expr IS unicode_normal_form NORMALIZED","a_expr:a_expr IS NOT NORMALIZED","a_expr:a_expr IS NOT unicode_normal_form NORMALIZED","a_expr:a_expr IS json_predicate_type_constraint json_key_uniqueness_constraint_opt","a_expr:a_expr IS NOT json_predicate_type_constraint json_key_uniqueness_constraint_opt","a_expr:DEFAULT",
    "b_expr:c_expr","b_expr:b_expr TYPECAST Typename","b_expr:'+' b_expr","b_expr:'-' b_expr","b_expr:b_expr '+' b_expr","b_expr:b_expr '-' b_expr","b_expr:b_expr '*' b_expr","b_expr:b_expr '/' b_expr",
    "b_expr:b_expr '%' b_expr","b_expr:b_expr '^' b_expr","b_expr:b_expr '<' b_expr","b_expr:b_expr '>' b_expr","b_expr:b_expr '=' b_expr","b_expr:b_expr LESS_EQUALS b_expr","b_expr:b_expr GREATER_EQUALS b_expr","b_expr:b_expr NOT_EQUALS b_expr",
    "b_expr:b_expr qual_Op b_expr","b_expr:qual_Op b_expr","b_expr:b_expr IS DISTINCT FROM b_expr","b_expr:b_expr IS NOT DISTINCT FROM b_expr","b_expr:b_expr IS DOCUMENT_P","b_expr:b_expr IS NOT DOCUMENT_P","c_expr:columnref","c_expr:AexprConst",
    "c_expr:PARAM opt_indirection","c_expr:'(' a_expr ')' opt_indirection","c_expr:case_expr","c_expr:func_expr","c_expr:select_with_parens","c_expr:select_with_parens indirection","c_expr:EXISTS select_with_parens","c_expr:ARRAY select_with_parens",
    "c_expr:ARRAY array_expr","c_expr:explicit_row","c_expr:implicit_row","c_expr:GROUPING '(' expr_list ')'","func_application:func_name '(' ')'","func_application:func_name '(' func_arg_list opt_sort_clause ')'","func_application:func_name '(' VARIADIC func_arg_expr opt_sort_clause ')'","func_application:func_name '(' func_arg_list ',' VARIADIC func_arg_expr opt_sort_clause ')'",
    "func_application:func_name '(' ALL func_arg_list opt_sort_clause ')'","func_application:func_name '(' DISTINCT func_arg_list opt_sort_clause ')'","func_application:func_name '(' '*' ')'","func_expr:func_application within_group_clause filter_clause over_clause","func_expr:json_aggregate_func filter_clause over_clause","func_expr:func_expr_common_subexpr","func_expr_windowless:func_application","func_expr_windowless:func_expr_common_subexpr",
    "func_expr_windowless:json_aggregate_func","func_expr_common_subexpr:COLLATION FOR '(' a_expr ')'","func_expr_common_subexpr:CURRENT_DATE","func_expr_common_subexpr:CURRENT_TIME","func_expr_common_subexpr:CURRENT_TIME '(' Iconst ')'","func_expr_common_subexpr:CURRENT_TIMESTAMP","func_expr_common_subexpr:CURRENT_TIMESTAMP '(' Iconst ')'","func_expr_common_subexpr:LOCALTIME",
    "func_expr_common_subexpr:LOCALTIME '(' Iconst ')'","func_expr_common_subexpr:LOCALTIMESTAMP","func_expr_common_subexpr:LOCALTIMESTAMP '(' Iconst ')'","func_expr_common_subexpr:CURRENT_ROLE","func_expr_common_subexpr:CURRENT_USER","func_expr_common_subexpr:SESSION_USER","func_expr_common_subexpr:SYSTEM_USER","func_expr_common_subexpr:USER",
    "func_expr_common_subexpr:CURRENT_CATALOG","func_expr_common_subexpr:CURRENT_SCHEMA","func_expr_common_subexpr:CAST '(' a_expr AS Typename ')'","func_expr_common_subexpr:EXTRACT '(' extract_list ')'","func_expr_common_subexpr:NORMALIZE '(' a_expr ')'","func_expr_common_subexpr:NORMALIZE '(' a_expr ',' unicode_normal_form ')'","func_expr_common_subexpr:OVERLAY '(' overlay_list ')'","func_expr_common_subexpr:OVERLAY '(' func_arg_list_opt ')'",
    "func_expr_common_subexpr:POSITION '(' position_list ')'","func_expr_common_subexpr:SUBSTRING '(' substr_list ')'","func_expr_common_subexpr:SUBSTRING '(' func_arg_list_opt ')'","func_expr_common_subexpr:TREAT '(' a_expr AS Typename ')'","func_expr_common_subexpr:TRIM '(' BOTH trim_list ')'","func_expr_common_subexpr:TRIM '(' LEADING trim_list ')'","func_expr_common_subexpr:TRIM '(' TRAILING trim_list ')'","func_expr_common_subexpr:TRIM '(' trim_list ')'",
    "func_expr_common_subexpr:NULLIF '(' a_expr ',' a_expr ')'","func_expr_common_subexpr:COALESCE '(' expr_list ')'","func_expr_common_subexpr:GREATEST '(' expr_list ')'","func_expr_common_subexpr:LEAST '(' expr_list ')'","func_expr_common_subexpr:XMLCONCAT '(' expr_list ')'","func_expr_common_subexpr:XMLELEMENT '(' NAME_P ColLabel ')'","func_expr_common_subexpr:XMLELEMENT '(' NAME_P ColLabel ',' xml_attributes ')'","func_expr_common_subexpr:XMLELEMENT '(' NAME_P ColLabel ',' expr_list ')'",
    "func_expr_common_subexpr:XMLELEMENT '(' NAME_P ColLabel ',' xml_attributes ',' expr_list ')'","func_expr_common_subexpr:XMLEXISTS '(' c_expr xmlexists_argument ')'","func_expr_common_subexpr:XMLFOREST '(' xml_attribute_list ')'","func_expr_common_subexpr:XMLPARSE '(' document_or_content a_expr xml_whitespace_option ')'","func_expr_common_subexpr:XMLPI '(' NAME_P ColLabel ')'","func_expr_common_subexpr:XMLPI '(' NAME_P ColLabel ',' a_expr ')'","func_expr_common_subexpr:XMLROOT '(' a_expr ',' xml_root_version opt_xml_root_standalone ')'","func_expr_common_subexpr:XMLSERIALIZE '(' document_or_content a_expr AS SimpleTypename xml_indent_option ')'",
    "func_expr_common_subexpr:JSON_OBJECT '(' func_arg_list ')'","func_expr_common_subexpr:JSON_OBJECT '(' json_name_and_value_list json_object_constructor_null_clause_opt json_key_uniqueness_constraint_opt json_output_clause_opt ')'","func_expr_common_subexpr:JSON_OBJECT '(' json_output_clause_opt ')'","func_expr_common_subexpr:JSON_ARRAY '(' json_value_expr_list json_array_constructor_null_clause_opt json_output_clause_opt ')'","func_expr_common_subexpr:JSON_ARRAY '(' select_no_parens json_format_clause_opt json_output_clause_opt ')'","func_expr_common_subexpr:JSON_ARRAY '(' json_output_clause_opt ')'","xml_root_version:VERSION_P a_expr","xml_root_version:VERSION_P NO VALUE_P",
    "opt_xml_root_standalone:',' STANDALONE_P YES_P","opt_xml_root_standalone:',' STANDALONE_P NO","opt_xml_root_standalone:',' STANDALONE_P NO VALUE_P","opt_xml_root_standalone: /* EMPTY */","xml_attributes:XMLATTRIBUTES '(' xml_attribute_list ')'","xml_attribute_list:xml_attribute_el","xml_attribute_list:xml_attribute_list ',' xml_attribute_el","xml_attribute_el:a_expr AS ColLabel",
    "xml_attribute_el:a_expr","document_or_content:DOCUMENT_P","document_or_content:CONTENT_P","xml_indent_option:INDENT","xml_indent_option:NO INDENT","xml_indent_option: /* EMPTY */","xml_whitespace_option:PRESERVE WHITESPACE_P","xml_whitespace_option:STRIP_P WHITESPACE_P",
    "xml_whitespace_option: /* EMPTY */","xmlexists_argument:PASSING c_expr","xmlexists_argument:PASSING c_expr xml_passing_mech","xmlexists_argument:PASSING xml_passing_mech c_expr","xmlexists_argument:PASSING xml_passing_mech c_expr xml_passing_mech","xml_passing_mech:BY REF_P","xml_passing_mech:BY VALUE_P","within_group_clause:WITHIN GROUP_P '(' sort_clause ')'",
    "within_group_clause: /* EMPTY */","filter_clause:FILTER '(' WHERE a_expr ')'","filter_clause: /* EMPTY */","window_clause:WINDOW window_definition_list","window_clause: /* EMPTY */","window_definition_list:window_definition","window_definition_list:window_definition_list ',' window_definition","window_definition:ColId AS window_specification",
    "over_clause:OVER window_specification","over_clause:OVER ColId","over_clause: /* EMPTY */","window_specification:'(' opt_existing_window_name opt_partition_clause opt_sort_clause opt_frame_clause ')'","opt_existing_window_name:ColId","opt_existing_window_name: /* EMPTY */","opt_partition_clause:PARTITION BY expr_list","opt_partition_clause: /* EMPTY */",
    "opt_frame_clause:RANGE frame_extent opt_window_exclusion_clause","opt_frame_clause:ROWS frame_extent opt_window_exclusion_clause","opt_frame_clause:GROUPS frame_extent opt_window_exclusion_clause","opt_frame_clause: /* EMPTY */","frame_extent:frame_bound","frame_extent:BETWEEN frame_bound AND frame_bound","frame_bound:UNBOUNDED PRECEDING","frame_bound:UNBOUNDED FOLLOWING",
    "frame_bound:CURRENT_P ROW","frame_bound:a_expr PRECEDING","frame_bound:a_expr FOLLOWING","opt_window_exclusion_clause:EXCLUDE CURRENT_P ROW","opt_window_exclusion_clause:EXCLUDE GROUP_P","opt_window_exclusion_clause:EXCLUDE TIES","opt_window_exclusion_clause:EXCLUDE NO OTHERS","opt_window_exclusion_clause: /* EMPTY */",
    "row:ROW '(' expr_list ')'","row:ROW '(' ')'","row:'(' expr_list ',' a_expr ')'","explicit_row:ROW '(' expr_list ')'","explicit_row:ROW '(' ')'","implicit_row:'(' expr_list ',' a_expr ')'","sub_type:ANY","sub_type:SOME",
    "sub_type:ALL","all_Op:Op","all_Op:MathOp","MathOp:'+'","MathOp:'-'","MathOp:'*'","MathOp:'/'","MathOp:'%'",
    "MathOp:'^'","MathOp:'<'","MathOp:'>'","MathOp:'='","MathOp:LESS_EQUALS","MathOp:GREATER_EQUALS","MathOp:NOT_EQUALS","qual_Op:Op",
    "qual_Op:OPERATOR '(' any_operator ')'","qual_all_Op:all_Op","qual_all_Op:OPERATOR '(' any_operator ')'","subquery_Op:all_Op","subquery_Op:OPERATOR '(' any_operator ')'","subquery_Op:LIKE","subquery_Op:NOT_LA LIKE","subquery_Op:ILIKE",
    "subquery_Op:NOT_LA ILIKE","expr_list:a_expr","expr_list:expr_list ',' a_expr","func_arg_list:func_arg_expr","func_arg_list:func_arg_list ',' func_arg_expr","func_arg_expr:a_expr","func_arg_expr:param_name COLON_EQUALS a_expr","func_arg_expr:param_name EQUALS_GREATER a_expr",
    "func_arg_list_opt:func_arg_list","func_arg_list_opt: /* EMPTY */","type_list:Typename","type_list:type_list ',' Typename","array_expr:'[' expr_list ']'","array_expr:'[' array_expr_list ']'","array_expr:'[' ']'","array_expr_list:array_expr",
    "array_expr_list:array_expr_list ',' array_expr","extract_list:extract_arg FROM a_expr","extract_arg:IDENT","extract_arg:YEAR_P","extract_arg:MONTH_P","extract_arg:DAY_P","extract_arg:HOUR_P","extract_arg:MINUTE_P",
    "extract_arg:SECOND_P","extract_arg:Sconst","unicode_normal_form:NFC","unicode_normal_form:NFD","unicode_normal_form:NFKC","unicode_normal_form:NFKD","overlay_list:a_expr PLACING a_expr FROM a_expr FOR a_expr","overlay_list:a_expr PLACING a_expr FROM a_expr",
    "position_list:b_expr IN_P b_expr","substr_list:a_expr FROM a_expr FOR a_expr","substr_list:a_expr FOR a_expr FROM a_expr","substr_list:a_expr FROM a_expr","substr_list:a_expr FOR a_expr","substr_list:a_expr SIMILAR a_expr ESCAPE a_expr","trim_list:a_expr FROM expr_list","trim_list:FROM expr_list",
    "trim_list:expr_list","in_expr:select_with_parens","in_expr:'(' expr_list ')'","case_expr:CASE case_arg when_clause_list case_default END_P","when_clause_list:when_clause","when_clause_list:when_clause_list when_clause","when_clause:WHEN a_expr THEN a_expr","case_default:ELSE a_expr",
    "case_default: /* EMPTY */","case_arg:a_expr","case_arg: /* EMPTY */","columnref:ColId","columnref:ColId indirection","indirection_el:'.' attr_name","indirection_el:'.' '*'","indirection_el:'[' a_expr ']'",
    "indirection_el:'[' opt_slice_bound ':' opt_slice_bound ']'","opt_slice_bound:a_expr","opt_slice_bound: /* EMPTY */","indirection:indirection_el","indirection:indirection indirection_el","opt_indirection: /* EMPTY */","opt_indirection:opt_indirection indirection_el","opt_asymmetric:ASYMMETRIC",
    "opt_asymmetric: /* EMPTY */","json_value_expr:a_expr json_format_clause_opt","json_format_clause_opt:FORMAT_LA JSON json_encoding_clause_opt","json_format_clause_opt: /* EMPTY */","json_encoding_clause_opt:ENCODING name","json_encoding_clause_opt: /* EMPTY */","json_output_clause_opt:RETURNING Typename json_format_clause_opt","json_output_clause_opt: /* EMPTY */",
    "json_predicate_type_constraint:JSON","json_predicate_type_constraint:JSON VALUE_P","json_predicate_type_constraint:JSON ARRAY","json_predicate_type_constraint:JSON OBJECT_P","json_predicate_type_constraint:JSON SCALAR","json_key_uniqueness_constraint_opt:WITH UNIQUE KEYS","json_key_uniqueness_constraint_opt:WITH UNIQUE","json_key_uniqueness_constraint_opt:WITHOUT UNIQUE KEYS",
    "json_key_uniqueness_constraint_opt:WITHOUT UNIQUE","json_key_uniqueness_constraint_opt: /* EMPTY */","json_name_and_value_list:json_name_and_value","json_name_and_value_list:json_name_and_value_list ',' json_name_and_value","json_name_and_value:c_expr VALUE_P json_value_expr","json_name_and_value:a_expr ':' json_value_expr","json_object_constructor_null_clause_opt:NULL_P ON NULL_P","json_object_constructor_null_clause_opt:ABSENT ON NULL_P",
    "json_object_constructor_null_clause_opt: /* EMPTY */","json_array_constructor_null_clause_opt:NULL_P ON NULL_P","json_array_constructor_null_clause_opt:ABSENT ON NULL_P","json_array_constructor_null_clause_opt: /* EMPTY */","json_value_expr_list:json_value_expr","json_value_expr_list:json_value_expr_list ',' json_value_expr","json_aggregate_func:JSON_OBJECTAGG '(' json_name_and_value json_object_constructor_null_clause_opt json_key_uniqueness_constraint_opt json_output_clause_opt ')'","json_aggregate_func:JSON_ARRAYAGG '(' json_value_expr json_array_aggregate_order_by_clause_opt json_array_constructor_null_clause_opt json_output_clause_opt ')'",
    "json_array_aggregate_order_by_clause_opt:ORDER BY sortby_list","json_array_aggregate_order_by_clause_opt: /* EMPTY */","opt_target_list:target_list","opt_target_list: /* EMPTY */","target_list:target_el","target_list:target_list ',' target_el","target_el:a_expr AS ColLabel","target_el:a_expr BareColLabel",
    "target_el:a_expr","target_el:'*'","qualified_name_list:qualified_name","qualified_name_list:qualified_name_list ',' qualified_name","qualified_name:ColId","qualified_name:ColId indirection","name_list:name","name_list:name_list ',' name",
    "name:ColId","attr_name:ColLabel","file_name:Sconst","func_name:type_function_name","func_name:ColId indirection","AexprConst:Iconst","AexprConst:FCONST","AexprConst:Sconst",
    "AexprConst:BCONST","AexprConst:XCONST","AexprConst:func_name Sconst","AexprConst:func_name '(' func_arg_list opt_sort_clause ')' Sconst","AexprConst:ConstTypename Sconst","AexprConst:ConstInterval Sconst opt_interval","AexprConst:ConstInterval '(' Iconst ')' Sconst","AexprConst:TRUE_P",
    "AexprConst:FALSE_P","AexprConst:NULL_P","Iconst:ICONST","Sconst:SCONST","SignedIconst:Iconst","SignedIconst:'+' Iconst","SignedIconst:'-' Iconst","RoleId:RoleSpec",
    "RoleSpec:NonReservedWord","RoleSpec:CURRENT_ROLE","RoleSpec:CURRENT_USER","RoleSpec:SESSION_USER","role_list:RoleSpec","role_list:role_list ',' RoleSpec","PLpgSQL_Expr:opt_distinct_clause opt_target_list from_clause where_clause group_clause having_clause window_clause opt_sort_clause opt_select_limit opt_for_locking_clause","PLAssignStmt:plassign_target opt_indirection plassign_equals PLpgSQL_Expr",
    "plassign_target:ColId","plassign_target:PARAM","plassign_equals:COLON_EQUALS","plassign_equals:'='","ColId:IDENT","ColId:unreserved_keyword","ColId:col_name_keyword","type_function_name:IDENT",
    "type_function_name:unreserved_keyword","type_function_name:type_func_name_keyword","NonReservedWord:IDENT","NonReservedWord:unreserved_keyword","NonReservedWord:col_name_keyword","NonReservedWord:type_func_name_keyword","ColLabel:IDENT","ColLabel:unreserved_keyword",
    "ColLabel:col_name_keyword","ColLabel:type_func_name_keyword","ColLabel:reserved_keyword","BareColLabel:IDENT","BareColLabel:bare_label_keyword","unreserved_keyword:ABORT_P","unreserved_keyword:ABSENT","unreserved_keyword:ABSOLUTE_P",
    "unreserved_keyword:ACCESS","unreserved_keyword:ACTION","unreserved_keyword:ADD_P","unreserved_keyword:ADMIN","unreserved_keyword:AFTER","unreserved_keyword:AGGREGATE","unreserved_keyword:ALSO","unreserved_keyword:ALTER",
    "unreserved_keyword:ALWAYS","unreserved_keyword:ASENSITIVE","unreserved_keyword:ASSERTION","unreserved_keyword:ASSIGNMENT","unreserved_keyword:AT","unreserved_keyword:ATOMIC","unreserved_keyword:ATTACH","unreserved_keyword:ATTRIBUTE",
    "unreserved_keyword:BACKWARD","unreserved_keyword:BEFORE","unreserved_keyword:BEGIN_P","unreserved_keyword:BREADTH","unreserved_keyword:BY","unreserved_keyword:CACHE","unreserved_keyword:CALL","unreserved_keyword:CALLED",
    "unreserved_keyword:CASCADE","unreserved_keyword:CASCADED","unreserved_keyword:CATALOG_P","unreserved_keyword:CHAIN","unreserved_keyword:CHARACTERISTICS","unreserved_keyword:CHECKPOINT","unreserved_keyword:CLASS","unreserved_keyword:CLOSE",
    "unreserved_keyword:CLUSTER","unreserved_keyword:COLUMNS","unreserved_keyword:COMMENT","unreserved_keyword:COMMENTS","unreserved_keyword:COMMIT","unreserved_keyword:COMMITTED","unreserved_keyword:COMPRESSION","unreserved_keyword:CONFIGURATION",
    "unreserved_keyword:CONFLICT","unreserved_keyword:CONNECTION","unreserved_keyword:CONSTRAINTS","unreserved_keyword:CONTENT_P","unreserved_keyword:CONTINUE_P","unreserved_keyword:CONVERSION_P","unreserved_keyword:COPY","unreserved_keyword:COST",
    "unreserved_keyword:CSV","unreserved_keyword:CUBE","unreserved_keyword:CURRENT_P","unreserved_keyword:CURSOR","unreserved_keyword:CYCLE","unreserved_keyword:DATA_P","unreserved_keyword:DATABASE","unreserved_keyword:DAY_P",
    "unreserved_keyword:DEALLOCATE","unreserved_keyword:DECLARE","unreserved_keyword:DEFAULTS","unreserved_keyword:DEFERRED","unreserved_keyword:DEFINER","unreserved_keyword:DELETE_P","unreserved_keyword:DELIMITER","unreserved_keyword:DELIMITERS",
    "unreserved_keyword:DEPENDS","unreserved_keyword:DEPTH","unreserved_keyword:DETACH","unreserved_keyword:DICTIONARY","unreserved_keyword:DISABLE_P","unreserved_keyword:DISCARD","unreserved_keyword:DOCUMENT_P","unreserved_keyword:DOMAIN_P",
    "unreserved_keyword:DOUBLE_P","unreserved_keyword:DROP","unreserved_keyword:EACH","unreserved_keyword:ENABLE_P","unreserved_keyword:ENCODING","unreserved_keyword:ENCRYPTED","unreserved_keyword:ENUM_P","unreserved_keyword:ESCAPE",
    "unreserved_keyword:EVENT","unreserved_keyword:EXCLUDE","unreserved_keyword:EXCLUDING","unreserved_keyword:EXCLUSIVE","unreserved_keyword:EXECUTE","unreserved_keyword:EXPLAIN","unreserved_keyword:EXPRESSION","unreserved_keyword:EXTENSION",
    "unreserved_keyword:EXTERNAL","unreserved_keyword:FAMILY","unreserved_keyword:FILTER","unreserved_keyword:FINALIZE","unreserved_keyword:FIRST_P","unreserved_keyword:FOLLOWING","unreserved_keyword:FORCE","unreserved_keyword:FORMAT",
    "unreserved_keyword:FORWARD","unreserved_keyword:FUNCTION","unreserved_keyword:FUNCTIONS","unreserved_keyword:GENERATED","unreserved_keyword:GLOBAL","unreserved_keyword:GRANTED","unreserved_keyword:GROUPS","unreserved_keyword:HANDLER",
    "unreserved_keyword:HEADER_P","unreserved_keyword:HOLD","unreserved_keyword:HOUR_P","unreserved_keyword:IDENTITY_P","unreserved_keyword:IF_P","unreserved_keyword:IMMEDIATE","unreserved_keyword:IMMUTABLE","unreserved_keyword:IMPLICIT_P",
    "unreserved_keyword:IMPORT_P","unreserved_keyword:INCLUDE","unreserved_keyword:INCLUDING","unreserved_keyword:INCREMENT","unreserved_keyword:INDENT","unreserved_keyword:INDEX","unreserved_keyword:INDEXES","unreserved_keyword:INHERIT",
    "unreserved_keyword:INHERITS","unreserved_keyword:INLINE_P","unreserved_keyword:INPUT_P","unreserved_keyword:INSENSITIVE","unreserved_keyword:INSERT","unreserved_keyword:INSTEAD","unreserved_keyword:INVOKER","unreserved_keyword:ISOLATION",
    "unreserved_keyword:JSON","unreserved_keyword:KEY","unreserved_keyword:KEYS","unreserved_keyword:LABEL","unreserved_keyword:LANGUAGE","unreserved_keyword:LARGE_P","unreserved_keyword:LAST_P","unreserved_keyword:LEAKPROOF",
    "unreserved_keyword:LEVEL","unreserved_keyword:LISTEN","unreserved_keyword:LOAD","unreserved_keyword:LOCAL","unreserved_keyword:LOCATION","unreserved_keyword:LOCK_P","unreserved_keyword:LOCKED","unreserved_keyword:LOGGED",
    "unreserved_keyword:MAPPING","unreserved_keyword:MATCH","unreserved_keyword:MATCHED","unreserved_keyword:MATERIALIZED","unreserved_keyword:MAXVALUE","unreserved_keyword:MERGE","unreserved_keyword:METHOD","unreserved_keyword:MINUTE_P",
    "unreserved_keyword:MINVALUE","unreserved_keyword:MODE","unreserved_keyword:MONTH_P","unreserved_keyword:MOVE","unreserved_keyword:NAME_P","unreserved_keyword:NAMES","unreserved_keyword:NEW","unreserved_keyword:NEXT",
    "unreserved_keyword:NFC","unreserved_keyword:NFD","unreserved_keyword:NFKC","unreserved_keyword:NFKD","unreserved_keyword:NO","unreserved_keyword:NORMALIZED","unreserved_keyword:NOTHING","unreserved_keyword:NOTIFY",
    "unreserved_keyword:NOWAIT","unreserved_keyword:NULLS_P","unreserved_keyword:OBJECT_P","unreserved_keyword:OF","unreserved_keyword:OFF","unreserved_keyword:OIDS","unreserved_keyword:OLD","unreserved_keyword:OPERATOR",
    "unreserved_keyword:OPTION","unreserved_keyword:OPTIONS","unreserved_keyword:ORDINALITY","unreserved_keyword:OTHERS","unreserved_keyword:OVER","unreserved_keyword:OVERRIDING","unreserved_keyword:OWNED","unreserved_keyword:OWNER",
    "unreserved_keyword:PARALLEL","unreserved_keyword:PARAMETER","unreserved_keyword:PARSER","unreserved_keyword:PARTIAL","unreserved_keyword:PARTITION","unreserved_keyword:PASSING","unreserved_keyword:PASSWORD","unreserved_keyword:PLANS",
    "unreserved_keyword:POLICY","unreserved_keyword:PRECEDING","unreserved_keyword:PREPARE","unreserved_keyword:PREPARED","unreserved_keyword:PRESERVE","unreserved_keyword:PRIOR","unreserved_keyword:PRIVILEGES","unreserved_keyword:PROCEDURAL",
    "unreserved_keyword:PROCEDURE","unreserved_keyword:PROCEDURES","unreserved_keyword:PROGRAM","unreserved_keyword:PUBLICATION","unreserved_keyword:QUOTE","unreserved_keyword:RANGE","unreserved_keyword:READ","unreserved_keyword:REASSIGN",
    "unreserved_keyword:RECHECK","unreserved_keyword:RECURSIVE","unreserved_keyword:REF_P","unreserved_keyword:REFERENCING","unreserved_keyword:REFRESH","unreserved_keyword:REINDEX","unreserved_keyword:RELATIVE_P","unreserved_keyword:RELEASE",
    "unreserved_keyword:RENAME","unreserved_keyword:REPEATABLE","unreserved_keyword:REPLACE","unreserved_keyword:REPLICA","unreserved_keyword:RESET","unreserved_keyword:RESTART","unreserved_keyword:RESTRICT","unreserved_keyword:RETURN",
    "unreserved_keyword:RETURNS","unreserved_keyword:REVOKE","unreserved_keyword:ROLE","unreserved_keyword:ROLLBACK","unreserved_keyword:ROLLUP","unreserved_keyword:ROUTINE","unreserved_keyword:ROUTINES","unreserved_keyword:ROWS",
    "unreserved_keyword:RULE","unreserved_keyword:SAVEPOINT","unreserved_keyword:SCALAR","unreserved_keyword:SCHEMA","unreserved_keyword:SCHEMAS","unreserved_keyword:SCROLL","unreserved_keyword:SEARCH","unreserved_keyword:SECOND_P",
    "unreserved_keyword:SECURITY","unreserved_keyword:SEQUENCE","unreserved_keyword:SEQUENCES","unreserved_keyword:SERIALIZABLE","unreserved_keyword:SERVER","unreserved_keyword:SESSION","unreserved_keyword:SET","unreserved_keyword:SETS",
    "unreserved_keyword:SHARE","unreserved_keyword:SHOW","unreserved_keyword:SIMPLE","unreserved_keyword:SKIP","unreserved_keyword:SNAPSHOT","unreserved_keyword:SQL_P","unreserved_keyword:STABLE","unreserved_keyword:STANDALONE_P",
    "unreserved_keyword:START","unreserved_keyword:STATEMENT","unreserved_keyword:STATISTICS","unreserved_keyword:STDIN","unreserved_keyword:STDOUT","unreserved_keyword:STORAGE","unreserved_keyword:STORED","unreserved_keyword:STRICT_P",
    "unreserved_keyword:STRIP_P","unreserved_keyword:SUBSCRIPTION","unreserved_keyword:SUPPORT","unreserved_keyword:SYSID","unreserved_keyword:SYSTEM_P","unreserved_keyword:TABLES","unreserved_keyword:TABLESPACE","unreserved_keyword:TEMP",
    "unreserved_keyword:TEMPLATE","unreserved_keyword:TEMPORARY","unreserved_keyword:TEXT_P","unreserved_keyword:TIES","unreserved_keyword:TRANSACTION","unreserved_keyword:TRANSFORM","unreserved_keyword:TRIGGER","unreserved_keyword:TRUNCATE",
    "unreserved_keyword:TRUSTED","unreserved_keyword:TYPE_P","unreserved_keyword:TYPES_P","unreserved_keyword:UESCAPE","unreserved_keyword:UNBOUNDED","unreserved_keyword:UNCOMMITTED","unreserved_keyword:UNENCRYPTED","unreserved_keyword:UNKNOWN",
    "unreserved_keyword:UNLISTEN","unreserved_keyword:UNLOGGED","unreserved_keyword:UNTIL","unreserved_keyword:UPDATE","unreserved_keyword:VACUUM","unreserved_keyword:VALID","unreserved_keyword:VALIDATE","unreserved_keyword:VALIDATOR",
    "unreserved_keyword:VALUE_P","unreserved_keyword:VARYING","unreserved_keyword:VERSION_P","unreserved_keyword:VIEW","unreserved_keyword:VIEWS","unreserved_keyword:VOLATILE","unreserved_keyword:WHITESPACE_P","unreserved_keyword:WITHIN",
    "unreserved_keyword:WITHOUT","unreserved_keyword:WORK","unreserved_keyword:WRAPPER","unreserved_keyword:WRITE","unreserved_keyword:XML_P","unreserved_keyword:YEAR_P","unreserved_keyword:YES_P","unreserved_keyword:ZONE",
    "col_name_keyword:BETWEEN","col_name_keyword:BIGINT","col_name_keyword:BIT","col_name_keyword:BOOLEAN_P","col_name_keyword:CHAR_P","col_name_keyword:CHARACTER","col_name_keyword:COALESCE","col_name_keyword:DEC",
    "col_name_keyword:DECIMAL_P","col_name_keyword:EXISTS","col_name_keyword:EXTRACT","col_name_keyword:FLOAT_P","col_name_keyword:GREATEST","col_name_keyword:GROUPING","col_name_keyword:INOUT","col_name_keyword:INT_P",
    "col_name_keyword:INTEGER","col_name_keyword:INTERVAL","col_name_keyword:JSON_ARRAY","col_name_keyword:JSON_ARRAYAGG","col_name_keyword:JSON_OBJECT","col_name_keyword:JSON_OBJECTAGG","col_name_keyword:LEAST","col_name_keyword:NATIONAL",
    "col_name_keyword:NCHAR","col_name_keyword:NONE","col_name_keyword:NORMALIZE","col_name_keyword:NULLIF","col_name_keyword:NUMERIC","col_name_keyword:OUT_P","col_name_keyword:OVERLAY","col_name_keyword:POSITION",
    "col_name_keyword:PRECISION","col_name_keyword:REAL","col_name_keyword:ROW","col_name_keyword:SETOF","col_name_keyword:SMALLINT","col_name_keyword:SUBSTRING","col_name_keyword:TIME","col_name_keyword:TIMESTAMP",
    "col_name_keyword:TREAT","col_name_keyword:TRIM","col_name_keyword:VALUES","col_name_keyword:VARCHAR","col_name_keyword:XMLATTRIBUTES","col_name_keyword:XMLCONCAT","col_name_keyword:XMLELEMENT","col_name_keyword:XMLEXISTS",
    "col_name_keyword:XMLFOREST","col_name_keyword:XMLNAMESPACES","col_name_keyword:XMLPARSE","col_name_keyword:XMLPI","col_name_keyword:XMLROOT","col_name_keyword:XMLSERIALIZE","col_name_keyword:XMLTABLE","type_func_name_keyword:AUTHORIZATION",
    "type_func_name_keyword:BINARY","type_func_name_keyword:COLLATION","type_func_name_keyword:CONCURRENTLY","type_func_name_keyword:CROSS","type_func_name_keyword:CURRENT_SCHEMA","type_func_name_keyword:FREEZE","type_func_name_keyword:FULL","type_func_name_keyword:ILIKE",
    "type_func_name_keyword:INNER_P","type_func_name_keyword:IS","type_func_name_keyword:ISNULL","type_func_name_keyword:JOIN","type_func_name_keyword:LEFT","type_func_name_keyword:LIKE","type_func_name_keyword:NATURAL","type_func_name_keyword:NOTNULL",
    "type_func_name_keyword:OUTER_P","type_func_name_keyword:OVERLAPS","type_func_name_keyword:RIGHT","type_func_name_keyword:SIMILAR","type_func_name_keyword:TABLESAMPLE","type_func_name_keyword:VERBOSE","reserved_keyword:ALL","reserved_keyword:ANALYSE",
    "reserved_keyword:ANALYZE","reserved_keyword:AND","reserved_keyword:ANY","reserved_keyword:ARRAY","reserved_keyword:AS","reserved_keyword:ASC","reserved_keyword:ASYMMETRIC","reserved_keyword:BOTH",
    "reserved_keyword:CASE","reserved_keyword:CAST","reserved_keyword:CHECK","reserved_keyword:COLLATE","reserved_keyword:COLUMN","reserved_keyword:CONSTRAINT","reserved_keyword:CREATE","reserved_keyword:CURRENT_CATALOG",
    "reserved_keyword:CURRENT_DATE","reserved_keyword:CURRENT_ROLE","reserved_keyword:CURRENT_TIME","reserved_keyword:CURRENT_TIMESTAMP","reserved_keyword:CURRENT_USER","reserved_keyword:DEFAULT","reserved_keyword:DEFERRABLE","reserved_keyword:DESC",
    "reserved_keyword:DISTINCT","reserved_keyword:DO","reserved_keyword:ELSE","reserved_keyword:END_P","reserved_keyword:EXCEPT","reserved_keyword:FALSE_P","reserved_keyword:FETCH","reserved_keyword:FOR",
    "reserved_keyword:FOREIGN","reserved_keyword:FROM","reserved_keyword:GRANT","reserved_keyword:GROUP_P","reserved_keyword:HAVING","reserved_keyword:IN_P","reserved_keyword:INITIALLY","reserved_keyword:INTERSECT",
    "reserved_keyword:INTO","reserved_keyword:LATERAL_P","reserved_keyword:LEADING","reserved_keyword:LIMIT","reserved_keyword:LOCALTIME","reserved_keyword:LOCALTIMESTAMP","reserved_keyword:NOT","reserved_keyword:NULL_P",
    "reserved_keyword:OFFSET","reserved_keyword:ON","reserved_keyword:ONLY","reserved_keyword:OR","reserved_keyword:ORDER","reserved_keyword:PLACING","reserved_keyword:PRIMARY","reserved_keyword:REFERENCES",
    "reserved_keyword:RETURNING","reserved_keyword:SELECT","reserved_keyword:SESSION_USER","reserved_keyword:SOME","reserved_keyword:SYMMETRIC","reserved_keyword:SYSTEM_USER","reserved_keyword:TABLE","reserved_keyword:THEN",
    "reserved_keyword:TO","reserved_keyword:TRAILING","reserved_keyword:TRUE_P","reserved_keyword:UNION","reserved_keyword:UNIQUE","reserved_keyword:USER","reserved_keyword:USING","reserved_keyword:VARIADIC",
    "reserved_keyword:WHEN","reserved_keyword:WHERE","reserved_keyword:WINDOW","reserved_keyword:WITH","bare_label_keyword:ABORT_P","bare_label_keyword:ABSENT","bare_label_keyword:ABSOLUTE_P","bare_label_keyword:ACCESS",
    "bare_label_keyword:ACTION","bare_label_keyword:ADD_P","bare_label_keyword:ADMIN","bare_label_keyword:AFTER","bare_label_keyword:AGGREGATE","bare_label_keyword:ALL","bare_label_keyword:ALSO","bare_label_keyword:ALTER",
    "bare_label_keyword:ALWAYS","bare_label_keyword:ANALYSE","bare_label_keyword:ANALYZE","bare_label_keyword:AND","bare_label_keyword:ANY","bare_label_keyword:ASC","bare_label_keyword:ASENSITIVE","bare_label_keyword:ASSERTION",
    "bare_label_keyword:ASSIGNMENT","bare_label_keyword:ASYMMETRIC","bare_label_keyword:AT","bare_label_keyword:ATOMIC","bare_label_keyword:ATTACH","bare_label_keyword:ATTRIBUTE","bare_label_keyword:AUTHORIZATION","bare_label_keyword:BACKWARD",
    "bare_label_keyword:BEFORE","bare_label_keyword:BEGIN_P","bare_label_keyword:BETWEEN","bare_label_keyword:BIGINT","bare_label_keyword:BINARY","bare_label_keyword:BIT","bare_label_keyword:BOOLEAN_P","bare_label_keyword:BOTH",
    "bare_label_keyword:BREADTH","bare_label_keyword:BY","bare_label_keyword:CACHE","bare_label_keyword:CALL","bare_label_keyword:CALLED","bare_label_keyword:CASCADE","bare_label_keyword:CASCADED","bare_label_keyword:CASE",
    "bare_label_keyword:CAST","bare_label_keyword:CATALOG_P","bare_label_keyword:CHAIN","bare_label_keyword:CHARACTERISTICS","bare_label_keyword:CHECK","bare_label_keyword:CHECKPOINT","bare_label_keyword:CLASS","bare_label_keyword:CLOSE",
    "bare_label_keyword:CLUSTER","bare_label_keyword:COALESCE","bare_label_keyword:COLLATE","bare_label_keyword:COLLATION","bare_label_keyword:COLUMN","bare_label_keyword:COLUMNS","bare_label_keyword:COMMENT","bare_label_keyword:COMMENTS",
    "bare_label_keyword:COMMIT","bare_label_keyword:COMMITTED","bare_label_keyword:COMPRESSION","bare_label_keyword:CONCURRENTLY","bare_label_keyword:CONFIGURATION","bare_label_keyword:CONFLICT","bare_label_keyword:CONNECTION","bare_label_keyword:CONSTRAINT",
    "bare_label_keyword:CONSTRAINTS","bare_label_keyword:CONTENT_P","bare_label_keyword:CONTINUE_P","bare_label_keyword:CONVERSION_P","bare_label_keyword:COPY","bare_label_keyword:COST","bare_label_keyword:CROSS","bare_label_keyword:CSV",
    "bare_label_keyword:CUBE","bare_label_keyword:CURRENT_P","bare_label_keyword:CURRENT_CATALOG","bare_label_keyword:CURRENT_DATE","bare_label_keyword:CURRENT_ROLE","bare_label_keyword:CURRENT_SCHEMA","bare_label_keyword:CURRENT_TIME","bare_label_keyword:CURRENT_TIMESTAMP",
    "bare_label_keyword:CURRENT_USER","bare_label_keyword:CURSOR","bare_label_keyword:CYCLE","bare_label_keyword:DATA_P","bare_label_keyword:DATABASE","bare_label_keyword:DEALLOCATE","bare_label_keyword:DEC","bare_label_keyword:DECIMAL_P",
    "bare_label_keyword:DECLARE","bare_label_keyword:DEFAULT","bare_label_keyword:DEFAULTS","bare_label_keyword:DEFERRABLE","bare_label_keyword:DEFERRED","bare_label_keyword:DEFINER","bare_label_keyword:DELETE_P","bare_label_keyword:DELIMITER",
    "bare_label_keyword:DELIMITERS","bare_label_keyword:DEPENDS","bare_label_keyword:DEPTH","bare_label_keyword:DESC","bare_label_keyword:DETACH","bare_label_keyword:DICTIONARY","bare_label_keyword:DISABLE_P","bare_label_keyword:DISCARD",
    "bare_label_keyword:DISTINCT","bare_label_keyword:DO","bare_label_keyword:DOCUMENT_P","bare_label_keyword:DOMAIN_P","bare_label_keyword:DOUBLE_P","bare_label_keyword:DROP","bare_label_keyword:EACH","bare_label_keyword:ELSE",
    "bare_label_keyword:ENABLE_P","bare_label_keyword:ENCODING","bare_label_keyword:ENCRYPTED","bare_label_keyword:END_P","bare_label_keyword:ENUM_P","bare_label_keyword:ESCAPE","bare_label_keyword:EVENT","bare_label_keyword:EXCLUDE",
    "bare_label_keyword:EXCLUDING","bare_label_keyword:EXCLUSIVE","bare_label_keyword:EXECUTE","bare_label_keyword:EXISTS","bare_label_keyword:EXPLAIN","bare_label_keyword:EXPRESSION","bare_label_keyword:EXTENSION","bare_label_keyword:EXTERNAL",
    "bare_label_keyword:EXTRACT","bare_label_keyword:FALSE_P","bare_label_keyword:FAMILY","bare_label_keyword:FINALIZE","bare_label_keyword:FIRST_P","bare_label_keyword:FLOAT_P","bare_label_keyword:FOLLOWING","bare_label_keyword:FORCE",
    "bare_label_keyword:FOREIGN","bare_label_keyword:FORMAT","bare_label_keyword:FORWARD","bare_label_keyword:FREEZE","bare_label_keyword:FULL","bare_label_keyword:FUNCTION","bare_label_keyword:FUNCTIONS","bare_label_keyword:GENERATED",
    "bare_label_keyword:GLOBAL","bare_label_keyword:GRANTED","bare_label_keyword:GREATEST","bare_label_keyword:GROUPING","bare_label_keyword:GROUPS","bare_label_keyword:HANDLER","bare_label_keyword:HEADER_P","bare_label_keyword:HOLD",
    "bare_label_keyword:IDENTITY_P","bare_label_keyword:IF_P","bare_label_keyword:ILIKE","bare_label_keyword:IMMEDIATE","bare_label_keyword:IMMUTABLE","bare_label_keyword:IMPLICIT_P","bare_label_keyword:IMPORT_P","bare_label_keyword:IN_P",
    "bare_label_keyword:INCLUDE","bare_label_keyword:INCLUDING","bare_label_keyword:INCREMENT","bare_label_keyword:INDENT","bare_label_keyword:INDEX","bare_label_keyword:INDEXES","bare_label_keyword:INHERIT","bare_label_keyword:INHERITS",
    "bare_label_keyword:INITIALLY","bare_label_keyword:INLINE_P","bare_label_keyword:INNER_P","bare_label_keyword:INOUT","bare_label_keyword:INPUT_P","bare_label_keyword:INSENSITIVE","bare_label_keyword:INSERT","bare_label_keyword:INSTEAD",
    "bare_label_keyword:INT_P","bare_label_keyword:INTEGER","bare_label_keyword:INTERVAL","bare_label_keyword:INVOKER","bare_label_keyword:IS","bare_label_keyword:ISOLATION","bare_label_keyword:JOIN","bare_label_keyword:JSON",
    "bare_label_keyword:JSON_ARRAY","bare_label_keyword:JSON_ARRAYAGG","bare_label_keyword:JSON_OBJECT","bare_label_keyword:JSON_OBJECTAGG","bare_label_keyword:KEY","bare_label_keyword:KEYS","bare_label_keyword:LABEL","bare_label_keyword:LANGUAGE",
    "bare_label_keyword:LARGE_P","bare_label_keyword:LAST_P","bare_label_keyword:LATERAL_P","bare_label_keyword:LEADING","bare_label_keyword:LEAKPROOF","bare_label_keyword:LEAST","bare_label_keyword:LEFT","bare_label_keyword:LEVEL",
    "bare_label_keyword:LIKE","bare_label_keyword:LISTEN","bare_label_keyword:LOAD","bare_label_keyword:LOCAL","bare_label_keyword:LOCALTIME","bare_label_keyword:LOCALTIMESTAMP","bare_label_keyword:LOCATION","bare_label_keyword:LOCK_P",
    "bare_label_keyword:LOCKED","bare_label_keyword:LOGGED","bare_label_keyword:MAPPING","bare_label_keyword:MATCH","bare_label_keyword:MATCHED","bare_label_keyword:MATERIALIZED","bare_label_keyword:MAXVALUE","bare_label_keyword:MERGE",
    "bare_label_keyword:METHOD","bare_label_keyword:MINVALUE","bare_label_keyword:MODE","bare_label_keyword:MOVE","bare_label_keyword:NAME_P","bare_label_keyword:NAMES","bare_label_keyword:NATIONAL","bare_label_keyword:NATURAL",
    "bare_label_keyword:NCHAR","bare_label_keyword:NEW","bare_label_keyword:NEXT","bare_label_keyword:NFC","bare_label_keyword:NFD","bare_label_keyword:NFKC","bare_label_keyword:NFKD","bare_label_keyword:NO",
    "bare_label_keyword:NONE","bare_label_keyword:NORMALIZE","bare_label_keyword:NORMALIZED","bare_label_keyword:NOT","bare_label_keyword:NOTHING","bare_label_keyword:NOTIFY","bare_label_keyword:NOWAIT","bare_label_keyword:NULL_P",
    "bare_label_keyword:NULLIF","bare_label_keyword:NULLS_P","bare_label_keyword:NUMERIC","bare_label_keyword:OBJECT_P","bare_label_keyword:OF","bare_label_keyword:OFF","bare_label_keyword:OIDS","bare_label_keyword:OLD",
    "bare_label_keyword:ONLY","bare_label_keyword:OPERATOR","bare_label_keyword:OPTION","bare_label_keyword:OPTIONS","bare_label_keyword:OR","bare_label_keyword:ORDINALITY","bare_label_keyword:OTHERS","bare_label_keyword:OUT_P",
    "bare_label_keyword:OUTER_P","bare_label_keyword:OVERLAY","bare_label_keyword:OVERRIDING","bare_label_keyword:OWNED","bare_label_keyword:OWNER","bare_label_keyword:PARALLEL","bare_label_keyword:PARAMETER","bare_label_keyword:PARSER",
    "bare_label_keyword:PARTIAL","bare_label_keyword:PARTITION","bare_label_keyword:PASSING","bare_label_keyword:PASSWORD","bare_label_keyword:PLACING","bare_label_keyword:PLANS","bare_label_keyword:POLICY","bare_label_keyword:POSITION",
    "bare_label_keyword:PRECEDING","bare_label_keyword:PREPARE","bare_label_keyword:PREPARED","bare_label_keyword:PRESERVE","bare_label_keyword:PRIMARY","bare_label_keyword:PRIOR","bare_label_keyword:PRIVILEGES","bare_label_keyword:PROCEDURAL",
    "bare_label_keyword:PROCEDURE","bare_label_keyword:PROCEDURES","bare_label_keyword:PROGRAM","bare_label_keyword:PUBLICATION","bare_label_keyword:QUOTE","bare_label_keyword:RANGE","bare_label_keyword:READ","bare_label_keyword:REAL",
    "bare_label_keyword:REASSIGN","bare_label_keyword:RECHECK","bare_label_keyword:RECURSIVE","bare_label_keyword:REF_P","bare_label_keyword:REFERENCES","bare_label_keyword:REFERENCING","bare_label_keyword:REFRESH","bare_label_keyword:REINDEX",
    "bare_label_keyword:RELATIVE_P","bare_label_keyword:RELEASE","bare_label_keyword:RENAME","bare_label_keyword:REPEATABLE","bare_label_keyword:REPLACE","bare_label_keyword:REPLICA","bare_label_keyword:RESET","bare_label_keyword:RESTART",
    "bare_label_keyword:RESTRICT","bare_label_keyword:RETURN","bare_label_keyword:RETURNS","bare_label_keyword:REVOKE","bare_label_keyword:RIGHT","bare_label_keyword:ROLE","bare_label_keyword:ROLLBACK","bare_label_keyword:ROLLUP",
    "bare_label_keyword:ROUTINE","bare_label_keyword:ROUTINES","bare_label_keyword:ROW","bare_label_keyword:ROWS","bare_label_keyword:RULE","bare_label_keyword:SAVEPOINT","bare_label_keyword:SCALAR","bare_label_keyword:SCHEMA",
    "bare_label_keyword:SCHEMAS","bare_label_keyword:SCROLL","bare_label_keyword:SEARCH","bare_label_keyword:SECURITY","bare_label_keyword:SELECT","bare_label_keyword:SEQUENCE","bare_label_keyword:SEQUENCES","bare_label_keyword:SERIALIZABLE",
    "bare_label_keyword:SERVER","bare_label_keyword:SESSION","bare_label_keyword:SESSION_USER","bare_label_keyword:SET","bare_label_keyword:SETOF","bare_label_keyword:SETS","bare_label_keyword:SHARE","bare_label_keyword:SHOW",
    "bare_label_keyword:SIMILAR","bare_label_keyword:SIMPLE","bare_label_keyword:SKIP","bare_label_keyword:SMALLINT","bare_label_keyword:SNAPSHOT","bare_label_keyword:SOME","bare_label_keyword:SQL_P","bare_label_keyword:STABLE",
    "bare_label_keyword:STANDALONE_P","bare_label_keyword:START","bare_label_keyword:STATEMENT","bare_label_keyword:STATISTICS","bare_label_keyword:STDIN","bare_label_keyword:STDOUT","bare_label_keyword:STORAGE","bare_label_keyword:STORED",
    "bare_label_keyword:STRICT_P","bare_label_keyword:STRIP_P","bare_label_keyword:SUBSCRIPTION","bare_label_keyword:SUBSTRING","bare_label_keyword:SUPPORT","bare_label_keyword:SYMMETRIC","bare_label_keyword:SYSID","bare_label_keyword:SYSTEM_P",
    "bare_label_keyword:SYSTEM_USER","bare_label_keyword:TABLE","bare_label_keyword:TABLES","bare_label_keyword:TABLESAMPLE","bare_label_keyword:TABLESPACE","bare_label_keyword:TEMP","bare_label_keyword:TEMPLATE","bare_label_keyword:TEMPORARY",
    "bare_label_keyword:TEXT_P","bare_label_keyword:THEN","bare_label_keyword:TIES","bare_label_keyword:TIME","bare_label_keyword:TIMESTAMP","bare_label_keyword:TRAILING","bare_label_keyword:TRANSACTION","bare_label_keyword:TRANSFORM",
    "bare_label_keyword:TREAT","bare_label_keyword:TRIGGER","bare_label_keyword:TRIM","bare_label_keyword:TRUE_P","bare_label_keyword:TRUNCATE","bare_label_keyword:TRUSTED","bare_label_keyword:TYPE_P","bare_label_keyword:TYPES_P",
    "bare_label_keyword:UESCAPE","bare_label_keyword:UNBOUNDED","bare_label_keyword:UNCOMMITTED","bare_label_keyword:UNENCRYPTED","bare_label_keyword:UNIQUE","bare_label_keyword:UNKNOWN","bare_label_keyword:UNLISTEN","bare_label_keyword:UNLOGGED",
    "bare_label_keyword:UNTIL","bare_label_keyword:UPDATE","bare_label_keyword:USER","bare_label_keyword:USING","bare_label_keyword:VACUUM","bare_label_keyword:VALID","bare_label_keyword:VALIDATE","bare_label_keyword:VALIDATOR",
    "bare_label_keyword:VALUE_P","bare_label_keyword:VALUES","bare_label_keyword:VARCHAR","bare_label_keyword:VARIADIC","bare_label_keyword:VERBOSE","bare_label_keyword:VERSION_P","bare_label_keyword:VIEW","bare_label_keyword:VIEWS",
    "bare_label_keyword:VOLATILE","bare_label_keyword:WHEN","bare_label_keyword:WHITESPACE_P","bare_label_keyword:WORK","bare_label_keyword:WRAPPER","bare_label_keyword:WRITE","bare_label_keyword:XML_P","bare_label_keyword:XMLATTRIBUTES",
    "bare_label_keyword:XMLCONCAT","bare_label_keyword:XMLELEMENT","bare_label_keyword:XMLEXISTS","bare_label_keyword:XMLFOREST","bare_label_keyword:XMLNAMESPACES","bare_label_keyword:XMLPARSE","bare_label_keyword:XMLPI","bare_label_keyword:XMLROOT",
    "bare_label_keyword:XMLSERIALIZE","bare_label_keyword:XMLTABLE","bare_label_keyword:YES_P","bare_label_keyword:ZONE",
];

pub static RULE_C_ACTION: &[&str] = &[
    "pg_yyget_extra(yyscanner)->parsetree = $1;\n\t\t\t\t(void) yynerrs;\t\t/* suppress compiler warning */","pg_yyget_extra(yyscanner)->parsetree = list_make1($2);","pg_yyget_extra(yyscanner)->parsetree =\n\t\t\t\t\tlist_make1(makeRawStmt($2, 0));","PLAssignStmt *n = (PLAssignStmt *) $2;\n\n\t\t\t\tn->nnames = 1;\n\t\t\t\tpg_yyget_extra(yyscanner)->parsetree =\n\t\t\t\t\tlist_make1(makeRawStmt((Node *) n, 0));","PLAssignStmt *n = (PLAssignStmt *) $2;\n\n\t\t\t\tn->nnames = 2;\n\t\t\t\tpg_yyget_extra(yyscanner)->parsetree =\n\t\t\t\t\tlist_make1(makeRawStmt((Node *) n, 0));","PLAssignStmt *n = (PLAssignStmt *) $2;\n\n\t\t\t\tn->nnames = 3;\n\t\t\t\tpg_yyget_extra(yyscanner)->parsetree =\n\t\t\t\t\tlist_make1(makeRawStmt((Node *) n, 0));","if ($1 != NIL)\n\t\t\t\t\t{\n\t\t\t\t\t\t/* update length of previous stmt */\n\t\t\t\t\t\tupdateRawStmtEnd(llast_node(RawStmt, $1), @2);\n\t\t\t\t\t}\n\t\t\t\t\tif ($3 != NULL)\n\t\t\t\t\t\t$$ = lappend($1, makeRawStmt($3, @2 + 1));\n\t\t\t\t\telse\n\t\t\t\t\t\t$$ = $1;","if ($1 != NULL)\n\t\t\t\t\t\t$$ = list_make1(makeRawStmt($1, 0));\n\t\t\t\t\telse\n\t\t\t\t\t\t$$ = NIL;",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","$$ = NULL;","$$ = $1;",
    "$$ = NULL;","$$ = $1;","$$ = NIL;","$$ = true;","$$ = false;","$$ = DROP_CASCADE;","$$ = DROP_RESTRICT;","$$ = DROP_RESTRICT; /* default */",
    "CallStmt   *n = makeNode(CallStmt);\n\n\t\t\t\t\tn->funccall = castNode(FuncCall, $2);\n\t\t\t\t\t$$ = (Node *) n;","CreateRoleStmt *n = makeNode(CreateRoleStmt);\n\n\t\t\t\t\tn->stmt_type = ROLESTMT_ROLE;\n\t\t\t\t\tn->role = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;","","","","$$ = lappend($1, $2);","$$ = NIL;","$$ = lappend($1, $2);",
    "$$ = NIL;","$$ = makeDefElem(\"password\",\n\t\t\t\t\t\t\t\t\t (Node *) makeString($2), @1);","$$ = makeDefElem(\"password\", NULL, @1);","/*\n\t\t\t\t\t * These days, passwords are always stored in encrypted\n\t\t\t\t\t * form, so there is no difference between PASSWORD and\n\t\t\t\t\t * ENCRYPTED PASSWORD.\n\t\t\t\t\t */\n\t\t\t\t\t$$ = makeDefElem(\"password\",\n\t\t\t\t\t\t\t\t\t (Node *) makeString($3), @1);","ereport(ERROR,\n\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t errmsg(\"UNENCRYPTED PASSWORD is no longer supported\"),\n\t\t\t\t\t\t\t errhint(\"Remove UNENCRYPTED to store the password in encrypted form instead.\"),\n\t\t\t\t\t\t\t parser_errposition(@1)));","$$ = makeDefElem(\"inherit\", (Node *) makeBoolean(true), @1);","$$ = makeDefElem(\"connectionlimit\", (Node *) makeInteger($3), @1);","$$ = makeDefElem(\"validUntil\", (Node *) makeString($3), @1);",
    "$$ = makeDefElem(\"rolemembers\", (Node *) $2, @1);","/*\n\t\t\t\t\t * We handle identifiers that aren't parser keywords with\n\t\t\t\t\t * the following special-case codes, to avoid bloating the\n\t\t\t\t\t * size of the main parser.\n\t\t\t\t\t */\n\t\t\t\t\tif (strcmp($1, \"superuser\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"superuser\", (Node *) makeBoolean(true), @1);\n\t\t\t\t\telse if (strcmp($1, \"nosuperuser\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"superuser\", (Node *) makeBoolean(false), @1);\n\t\t\t\t\telse if (strcmp($1, \"createrole\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"createrole\", (Node *) makeBoolean(true), @1);\n\t\t\t\t\telse if (strcmp($1, \"nocreaterole\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"createrole\", (Node *) makeBoolean(false), @1);\n\t\t\t\t\telse if (strcmp($1, \"replication\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"isreplication\", (Node *) makeBoolean(true), @1);\n\t\t\t\t\telse if (strcmp($1, \"noreplication\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"isreplication\", (Node *) makeBoolean(false), @1);\n\t\t\t\t\telse if (strcmp($1, \"createdb\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"createdb\", (Node *) makeBoolean(true), @1);\n\t\t\t\t\telse if (strcmp($1, \"nocreatedb\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"createdb\", (Node *) makeBoolean(false), @1);\n\t\t\t\t\telse if (strcmp($1, \"login\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"canlogin\", (Node *) makeBoolean(true), @1);\n\t\t\t\t\telse if (strcmp($1, \"nologin\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"canlogin\", (Node *) makeBoolean(false), @1);\n\t\t\t\t\telse if (strcmp($1, \"bypassrls\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"bypassrls\", (Node *) makeBoolean(true), @1);\n\t\t\t\t\telse if (strcmp($1, \"nobypassrls\") == 0)\n\t\t\t\t\t\t$$ = makeDefElem(\"bypassrls\", (Node *) makeBoolean(false), @1);\n\t\t\t\t\telse if (strcmp($1, \"noinherit\") == 0)\n\t\t\t\t\t{\n\t\t\t\t\t\t/*\n\t\t\t\t\t\t * Note that INHERIT is a keyword, so it's handled by main parser, but\n\t\t\t\t\t\t * NOINHERIT is handled here.\n\t\t\t\t\t\t */\n\t\t\t\t\t\t$$ = makeDefElem(\"inherit\", (Node *) makeBoolean(false), @1);\n\t\t\t\t\t}\n\t\t\t\t\telse\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"unrecognized role option \\\"%s\\\"\", $1),\n\t\t\t\t\t\t\t\t\t parser_errposition(@1)));","$$ = $1;","$$ = makeDefElem(\"sysid\", (Node *) makeInteger($2), @1);","$$ = makeDefElem(\"adminmembers\", (Node *) $2, @1);","$$ = makeDefElem(\"rolemembers\", (Node *) $2, @1);","$$ = makeDefElem(\"addroleto\", (Node *) $3, @1);","$$ = makeDefElem(\"addroleto\", (Node *) $3, @1);",
    "CreateRoleStmt *n = makeNode(CreateRoleStmt);\n\n\t\t\t\t\tn->stmt_type = ROLESTMT_USER;\n\t\t\t\t\tn->role = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;","AlterRoleStmt *n = makeNode(AlterRoleStmt);\n\n\t\t\t\t\tn->role = $3;\n\t\t\t\t\tn->action = +1;\t/* add, if there are members */\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;","AlterRoleStmt *n = makeNode(AlterRoleStmt);\n\n\t\t\t\t\tn->role = $3;\n\t\t\t\t\tn->action = +1;\t/* add, if there are members */\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;","$$ = NULL;","$$ = $3;","AlterRoleSetStmt *n = makeNode(AlterRoleSetStmt);\n\n\t\t\t\t\tn->role = $3;\n\t\t\t\t\tn->database = $4;\n\t\t\t\t\tn->setstmt = $5;\n\t\t\t\t\t$$ = (Node *) n;","AlterRoleSetStmt *n = makeNode(AlterRoleSetStmt);\n\n\t\t\t\t\tn->role = NULL;\n\t\t\t\t\tn->database = $4;\n\t\t\t\t\tn->setstmt = $5;\n\t\t\t\t\t$$ = (Node *) n;","AlterRoleSetStmt *n = makeNode(AlterRoleSetStmt);\n\n\t\t\t\t\tn->role = $3;\n\t\t\t\t\tn->database = $4;\n\t\t\t\t\tn->setstmt = $5;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterRoleSetStmt *n = makeNode(AlterRoleSetStmt);\n\n\t\t\t\t\tn->role = NULL;\n\t\t\t\t\tn->database = $4;\n\t\t\t\t\tn->setstmt = $5;\n\t\t\t\t\t$$ = (Node *) n;","DropRoleStmt *n = makeNode(DropRoleStmt);\n\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->roles = $3;\n\t\t\t\t\t$$ = (Node *) n;","DropRoleStmt *n = makeNode(DropRoleStmt);\n\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->roles = $5;\n\t\t\t\t\t$$ = (Node *) n;","DropRoleStmt *n = makeNode(DropRoleStmt);\n\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->roles = $3;\n\t\t\t\t\t$$ = (Node *) n;","DropRoleStmt *n = makeNode(DropRoleStmt);\n\n\t\t\t\t\tn->roles = $5;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","DropRoleStmt *n = makeNode(DropRoleStmt);\n\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->roles = $3;\n\t\t\t\t\t$$ = (Node *) n;","DropRoleStmt *n = makeNode(DropRoleStmt);\n\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->roles = $5;\n\t\t\t\t\t$$ = (Node *) n;","CreateRoleStmt *n = makeNode(CreateRoleStmt);\n\n\t\t\t\t\tn->stmt_type = ROLESTMT_GROUP;\n\t\t\t\t\tn->role = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterRoleStmt *n = makeNode(AlterRoleStmt);\n\n\t\t\t\t\tn->role = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->options = list_make1(makeDefElem(\"rolemembers\",\n\t\t\t\t\t\t\t\t\t\t\t\t\t\t(Node *) $6, @6));\n\t\t\t\t\t$$ = (Node *) n;","$$ = +1;","$$ = -1;","CreateSchemaStmt *n = makeNode(CreateSchemaStmt);\n\n\t\t\t\t\t/* One can omit the schema name or the authorization id. */\n\t\t\t\t\tn->schemaname = $3;\n\t\t\t\t\tn->authrole = $5;\n\t\t\t\t\tn->schemaElts = $6;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateSchemaStmt *n = makeNode(CreateSchemaStmt);\n\n\t\t\t\t\t/* ...but not both */\n\t\t\t\t\tn->schemaname = $3;\n\t\t\t\t\tn->authrole = NULL;\n\t\t\t\t\tn->schemaElts = $4;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateSchemaStmt *n = makeNode(CreateSchemaStmt);\n\n\t\t\t\t\t/* schema name can be omitted here, too */\n\t\t\t\t\tn->schemaname = $6;\n\t\t\t\t\tn->authrole = $8;\n\t\t\t\t\tif ($9 != NIL)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t\t errmsg(\"CREATE SCHEMA IF NOT EXISTS cannot include schema elements\"),\n\t\t\t\t\t\t\t\t parser_errposition(@9)));\n\t\t\t\t\tn->schemaElts = $9;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;","CreateSchemaStmt *n = makeNode(CreateSchemaStmt);\n\n\t\t\t\t\t/* ...but not here */\n\t\t\t\t\tn->schemaname = $6;\n\t\t\t\t\tn->authrole = NULL;\n\t\t\t\t\tif ($7 != NIL)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t\t errmsg(\"CREATE SCHEMA IF NOT EXISTS cannot include schema elements\"),\n\t\t\t\t\t\t\t\t parser_errposition(@7)));\n\t\t\t\t\tn->schemaElts = $7;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;","if (@$ < 0)\t\t\t/* see comments for YYLLOC_DEFAULT */\n\t\t\t\t\t\t@$ = @2;\n\t\t\t\t\t$$ = lappend($1, $2);",
    "$$ = NIL;","","","","","","","VariableSetStmt *n = $2;\n\n\t\t\t\t\tn->is_local = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "VariableSetStmt *n = $3;\n\n\t\t\t\t\tn->is_local = true;\n\t\t\t\t\t$$ = (Node *) n;","VariableSetStmt *n = $3;\n\n\t\t\t\t\tn->is_local = false;\n\t\t\t\t\t$$ = (Node *) n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_MULTI;\n\t\t\t\t\tn->name = \"TRANSACTION\";\n\t\t\t\t\tn->args = $2;\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_MULTI;\n\t\t\t\t\tn->name = \"SESSION CHARACTERISTICS\";\n\t\t\t\t\tn->args = $5;\n\t\t\t\t\t$$ = n;","","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_VALUE;\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\tn->args = $3;\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_VALUE;\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\tn->args = $3;\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_DEFAULT;\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\t$$ = n;",
    "VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_DEFAULT;\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\t$$ = n;","$$ = $1;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_CURRENT;\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_VALUE;\n\t\t\t\t\tn->name = \"timezone\";\n\t\t\t\t\tif ($3 != NULL)\n\t\t\t\t\t\tn->args = list_make1($3);\n\t\t\t\t\telse\n\t\t\t\t\t\tn->kind = VAR_SET_DEFAULT;\n\t\t\t\t\t$$ = n;","ereport(ERROR,\n\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t errmsg(\"current database cannot be changed\"),\n\t\t\t\t\t\t\t parser_errposition(@2)));\n\t\t\t\t\t$$ = NULL; /*not reached*/","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_VALUE;\n\t\t\t\t\tn->name = \"search_path\";\n\t\t\t\t\tn->args = list_make1(makeStringConst($2, @2));\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_VALUE;\n\t\t\t\t\tn->name = \"client_encoding\";\n\t\t\t\t\tif ($2 != NULL)\n\t\t\t\t\t\tn->args = list_make1(makeStringConst($2, @2));\n\t\t\t\t\telse\n\t\t\t\t\t\tn->kind = VAR_SET_DEFAULT;\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_VALUE;\n\t\t\t\t\tn->name = \"role\";\n\t\t\t\t\tn->args = list_make1(makeStringConst($2, @2));\n\t\t\t\t\t$$ = n;",
    "VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_VALUE;\n\t\t\t\t\tn->name = \"session_authorization\";\n\t\t\t\t\tn->args = list_make1(makeStringConst($3, @3));\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_DEFAULT;\n\t\t\t\t\tn->name = \"session_authorization\";\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_VALUE;\n\t\t\t\t\tn->name = \"xmloption\";\n\t\t\t\t\tn->args = list_make1(makeStringConst($3 == XMLOPTION_DOCUMENT ? \"DOCUMENT\" : \"CONTENT\", @3));\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_SET_MULTI;\n\t\t\t\t\tn->name = \"TRANSACTION SNAPSHOT\";\n\t\t\t\t\tn->args = list_make1(makeStringConst($3, @3));\n\t\t\t\t\t$$ = n;","$$ = $1;","$$ = psprintf(\"%s.%s\", $1, $3);","$$ = list_make1($1);","$$ = lappend($1, $3);",
    "$$ = makeStringConst($1, @1);","$$ = makeAConst($1, @1);","$$ = \"read uncommitted\";","$$ = \"read committed\";","$$ = \"repeatable read\";","$$ = \"serializable\";","$$ = \"true\";","$$ = \"false\";",
    "$$ = \"on\";","$$ = $1;","$$ = makeStringConst($1, @1);","$$ = makeStringConst($1, @1);","TypeName   *t = $1;\n\n\t\t\t\t\tif ($3 != NIL)\n\t\t\t\t\t{\n\t\t\t\t\t\tA_Const\t   *n = (A_Const *) linitial($3);\n\n\t\t\t\t\t\tif ((n->val.ival.ival & ~(INTERVAL_MASK(HOUR) | INTERVAL_MASK(MINUTE))) != 0)\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t errmsg(\"time zone interval must be HOUR or HOUR TO MINUTE\"),\n\t\t\t\t\t\t\t\t\t parser_errposition(@3)));\n\t\t\t\t\t}\n\t\t\t\t\tt->typmods = $3;\n\t\t\t\t\t$$ = makeStringConstCast($2, @2, t);","TypeName   *t = $1;\n\n\t\t\t\t\tt->typmods = list_make2(makeIntConst(INTERVAL_FULL_RANGE, -1),\n\t\t\t\t\t\t\t\t\t\t\tmakeIntConst($3, @3));\n\t\t\t\t\t$$ = makeStringConstCast($5, @5, t);","$$ = makeAConst($1, @1);","$$ = NULL;",
    "$$ = NULL;","$$ = $1;","$$ = NULL;","$$ = NULL;","$$ = $1;","$$ = $1;","$$ = (Node *) $2;","$$ = $1;",
    "VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_RESET;\n\t\t\t\t\tn->name = \"timezone\";\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_RESET;\n\t\t\t\t\tn->name = \"transaction_isolation\";\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_RESET;\n\t\t\t\t\tn->name = \"session_authorization\";\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_RESET;\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\t$$ = n;","VariableSetStmt *n = makeNode(VariableSetStmt);\n\n\t\t\t\t\tn->kind = VAR_RESET_ALL;\n\t\t\t\t\t$$ = n;","$$ = $2;","$$ = (VariableSetStmt *) $1;","$$ = $2;",
    "$$ = (VariableSetStmt *) $1;","VariableShowStmt *n = makeNode(VariableShowStmt);\n\n\t\t\t\t\tn->name = $2;\n\t\t\t\t\t$$ = (Node *) n;","VariableShowStmt *n = makeNode(VariableShowStmt);\n\n\t\t\t\t\tn->name = \"timezone\";\n\t\t\t\t\t$$ = (Node *) n;","VariableShowStmt *n = makeNode(VariableShowStmt);\n\n\t\t\t\t\tn->name = \"transaction_isolation\";\n\t\t\t\t\t$$ = (Node *) n;","VariableShowStmt *n = makeNode(VariableShowStmt);\n\n\t\t\t\t\tn->name = \"session_authorization\";\n\t\t\t\t\t$$ = (Node *) n;","VariableShowStmt *n = makeNode(VariableShowStmt);\n\n\t\t\t\t\tn->name = \"all\";\n\t\t\t\t\t$$ = (Node *) n;","ConstraintsSetStmt *n = makeNode(ConstraintsSetStmt);\n\n\t\t\t\t\tn->constraints = $3;\n\t\t\t\t\tn->deferred = $4;\n\t\t\t\t\t$$ = (Node *) n;","$$ = NIL;",
    "$$ = $1;","$$ = true;","$$ = false;","CheckPointStmt *n = makeNode(CheckPointStmt);\n\n\t\t\t\t\t$$ = (Node *) n;","DiscardStmt *n = makeNode(DiscardStmt);\n\n\t\t\t\t\tn->target = DISCARD_ALL;\n\t\t\t\t\t$$ = (Node *) n;","DiscardStmt *n = makeNode(DiscardStmt);\n\n\t\t\t\t\tn->target = DISCARD_TEMP;\n\t\t\t\t\t$$ = (Node *) n;","DiscardStmt *n = makeNode(DiscardStmt);\n\n\t\t\t\t\tn->target = DISCARD_TEMP;\n\t\t\t\t\t$$ = (Node *) n;","DiscardStmt *n = makeNode(DiscardStmt);\n\n\t\t\t\t\tn->target = DISCARD_PLANS;\n\t\t\t\t\t$$ = (Node *) n;",
    "DiscardStmt *n = makeNode(DiscardStmt);\n\n\t\t\t\t\tn->target = DISCARD_SEQUENCES;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->cmds = $4;\n\t\t\t\t\tn->objtype = OBJECT_TABLE;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->cmds = $6;\n\t\t\t\t\tn->objtype = OBJECT_TABLE;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->cmds = list_make1($4);\n\t\t\t\t\tn->objtype = OBJECT_TABLE;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->cmds = list_make1($6);\n\t\t\t\t\tn->objtype = OBJECT_TABLE;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableMoveAllStmt *n =\n\t\t\t\t\t\tmakeNode(AlterTableMoveAllStmt);\n\n\t\t\t\t\tn->orig_tablespacename = $6;\n\t\t\t\t\tn->objtype = OBJECT_TABLE;\n\t\t\t\t\tn->roles = NIL;\n\t\t\t\t\tn->new_tablespacename = $9;\n\t\t\t\t\tn->nowait = $10;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableMoveAllStmt *n =\n\t\t\t\t\t\tmakeNode(AlterTableMoveAllStmt);\n\n\t\t\t\t\tn->orig_tablespacename = $6;\n\t\t\t\t\tn->objtype = OBJECT_TABLE;\n\t\t\t\t\tn->roles = $9;\n\t\t\t\t\tn->new_tablespacename = $12;\n\t\t\t\t\tn->nowait = $13;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->cmds = $4;\n\t\t\t\t\tn->objtype = OBJECT_INDEX;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->cmds = $6;\n\t\t\t\t\tn->objtype = OBJECT_INDEX;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->cmds = list_make1($4);\n\t\t\t\t\tn->objtype = OBJECT_INDEX;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableMoveAllStmt *n =\n\t\t\t\t\t\tmakeNode(AlterTableMoveAllStmt);\n\n\t\t\t\t\tn->orig_tablespacename = $6;\n\t\t\t\t\tn->objtype = OBJECT_INDEX;\n\t\t\t\t\tn->roles = NIL;\n\t\t\t\t\tn->new_tablespacename = $9;\n\t\t\t\t\tn->nowait = $10;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableMoveAllStmt *n =\n\t\t\t\t\t\tmakeNode(AlterTableMoveAllStmt);\n\n\t\t\t\t\tn->orig_tablespacename = $6;\n\t\t\t\t\tn->objtype = OBJECT_INDEX;\n\t\t\t\t\tn->roles = $9;\n\t\t\t\t\tn->new_tablespacename = $12;\n\t\t\t\t\tn->nowait = $13;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->cmds = $4;\n\t\t\t\t\tn->objtype = OBJECT_SEQUENCE;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->cmds = $6;\n\t\t\t\t\tn->objtype = OBJECT_SEQUENCE;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->cmds = $4;\n\t\t\t\t\tn->objtype = OBJECT_VIEW;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->cmds = $6;\n\t\t\t\t\tn->objtype = OBJECT_VIEW;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->cmds = $5;\n\t\t\t\t\tn->objtype = OBJECT_MATVIEW;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $6;\n\t\t\t\t\tn->cmds = $7;\n\t\t\t\t\tn->objtype = OBJECT_MATVIEW;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableMoveAllStmt *n =\n\t\t\t\t\t\tmakeNode(AlterTableMoveAllStmt);\n\n\t\t\t\t\tn->orig_tablespacename = $7;\n\t\t\t\t\tn->objtype = OBJECT_MATVIEW;\n\t\t\t\t\tn->roles = NIL;\n\t\t\t\t\tn->new_tablespacename = $10;\n\t\t\t\t\tn->nowait = $11;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableMoveAllStmt *n =\n\t\t\t\t\t\tmakeNode(AlterTableMoveAllStmt);\n\n\t\t\t\t\tn->orig_tablespacename = $7;\n\t\t\t\t\tn->objtype = OBJECT_MATVIEW;\n\t\t\t\t\tn->roles = $10;\n\t\t\t\t\tn->new_tablespacename = $13;\n\t\t\t\t\tn->nowait = $14;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->cmds = $5;\n\t\t\t\t\tn->objtype = OBJECT_FOREIGN_TABLE;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\tn->relation = $6;\n\t\t\t\t\tn->cmds = $7;\n\t\t\t\t\tn->objtype = OBJECT_FOREIGN_TABLE;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make1($1);","$$ = lappend($1, $3);",
    "AlterTableCmd *n = makeNode(AlterTableCmd);\n\t\t\t\t\tPartitionCmd *cmd = makeNode(PartitionCmd);\n\n\t\t\t\t\tn->subtype = AT_AttachPartition;\n\t\t\t\t\tcmd->name = $3;\n\t\t\t\t\tcmd->bound = $4;\n\t\t\t\t\tcmd->concurrent = false;\n\t\t\t\t\tn->def = (Node *) cmd;\n\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\t\t\t\t\tPartitionCmd *cmd = makeNode(PartitionCmd);\n\n\t\t\t\t\tn->subtype = AT_DetachPartition;\n\t\t\t\t\tcmd->name = $3;\n\t\t\t\t\tcmd->bound = NULL;\n\t\t\t\t\tcmd->concurrent = $4;\n\t\t\t\t\tn->def = (Node *) cmd;\n\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\t\t\t\t\tPartitionCmd *cmd = makeNode(PartitionCmd);\n\n\t\t\t\t\tn->subtype = AT_DetachPartitionFinalize;\n\t\t\t\t\tcmd->name = $3;\n\t\t\t\t\tcmd->bound = NULL;\n\t\t\t\t\tcmd->concurrent = false;\n\t\t\t\t\tn->def = (Node *) cmd;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\t\t\t\t\tPartitionCmd *cmd = makeNode(PartitionCmd);\n\n\t\t\t\t\tn->subtype = AT_AttachPartition;\n\t\t\t\t\tcmd->name = $3;\n\t\t\t\t\tcmd->bound = NULL;\n\t\t\t\t\tcmd->concurrent = false;\n\t\t\t\t\tn->def = (Node *) cmd;\n\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_AddColumn;\n\t\t\t\t\tn->def = $2;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_AddColumn;\n\t\t\t\t\tn->def = $5;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_AddColumn;\n\t\t\t\t\tn->def = $3;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_AddColumn;\n\t\t\t\t\tn->def = $6;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_ColumnDefault;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropNotNull;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetNotNull;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropExpression;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropExpression;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetStatistics;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = (Node *) makeInteger($6);\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tif ($3 <= 0 || $3 > PG_INT16_MAX)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_INVALID_PARAMETER_VALUE),\n\t\t\t\t\t\t\t\t errmsg(\"column number must be in range from 1 to %d\", PG_INT16_MAX),\n\t\t\t\t\t\t\t\t parser_errposition(@3)));\n\n\t\t\t\t\tn->subtype = AT_SetStatistics;\n\t\t\t\t\tn->num = (int16) $3;\n\t\t\t\t\tn->def = (Node *) makeInteger($6);\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetOptions;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = (Node *) $5;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_ResetOptions;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = (Node *) $5;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetStorage;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = (Node *) makeString($5);\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetCompression;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = (Node *) makeString($5);\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\t\t\t\t\tConstraint *c = makeNode(Constraint);\n\n\t\t\t\t\tc->contype = CONSTR_IDENTITY;\n\t\t\t\t\tc->generated_when = $6;\n\t\t\t\t\tc->options = $9;\n\t\t\t\t\tc->location = @5;\n\n\t\t\t\t\tn->subtype = AT_AddIdentity;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = (Node *) c;\n\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetIdentity;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = (Node *) $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropIdentity;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropIdentity;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropColumn;\n\t\t\t\t\tn->name = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropColumn;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\t\t\t\t\tColumnDef *def = makeNode(ColumnDef);\n\n\t\t\t\t\tn->subtype = AT_AlterColumnType;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = (Node *) def;\n\t\t\t\t\t/* We only use these fields of the ColumnDef node */\n\t\t\t\t\tdef->typeName = $6;\n\t\t\t\t\tdef->collClause = (CollateClause *) $7;\n\t\t\t\t\tdef->raw_default = $8;\n\t\t\t\t\tdef->location = @3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_AlterColumnGenericOptions;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = (Node *) $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_AddConstraint;\n\t\t\t\t\tn->def = $2;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\t\t\t\t\tConstraint *c = makeNode(Constraint);\n\n\t\t\t\t\tn->subtype = AT_AlterConstraint;\n\t\t\t\t\tn->def = (Node *) c;\n\t\t\t\t\tc->contype = CONSTR_FOREIGN; /* others not supported, yet */\n\t\t\t\t\tc->conname = $3;\n\t\t\t\t\tprocessCASbits($4, @4, \"FOREIGN KEY\",\n\t\t\t\t\t\t\t\t\t&c->deferrable,\n\t\t\t\t\t\t\t\t\t&c->initdeferred,\n\t\t\t\t\t\t\t\t\tNULL, NULL, yyscanner);\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_ValidateConstraint;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropConstraint;\n\t\t\t\t\tn->name = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropConstraint;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropOids;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_ClusterOn;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropCluster;\n\t\t\t\t\tn->name = NULL;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetLogged;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetUnLogged;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_EnableTrig;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_EnableAlwaysTrig;\n\t\t\t\t\tn->name = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_EnableReplicaTrig;\n\t\t\t\t\tn->name = $4;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_EnableTrigAll;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_EnableTrigUser;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DisableTrig;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DisableTrigAll;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DisableTrigUser;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_EnableRule;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_EnableAlwaysRule;\n\t\t\t\t\tn->name = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_EnableReplicaRule;\n\t\t\t\t\tn->name = $4;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DisableRule;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_AddInherit;\n\t\t\t\t\tn->def = (Node *) $2;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropInherit;\n\t\t\t\t\tn->def = (Node *) $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\t\t\t\t\tTypeName   *def = makeTypeNameFromNameList($2);\n\n\t\t\t\t\tdef->location = @2;\n\t\t\t\t\tn->subtype = AT_AddOf;\n\t\t\t\t\tn->def = (Node *) def;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropOf;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_ChangeOwner;\n\t\t\t\t\tn->newowner = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetAccessMethod;\n\t\t\t\t\tn->name = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetTableSpace;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_SetRelOptions;\n\t\t\t\t\tn->def = (Node *) $2;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_ResetRelOptions;\n\t\t\t\t\tn->def = (Node *) $2;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_ReplicaIdentity;\n\t\t\t\t\tn->def = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_EnableRowSecurity;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DisableRowSecurity;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_ForceRowSecurity;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_NoForceRowSecurity;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_GenericOptions;\n\t\t\t\t\tn->def = (Node *) $1;\n\t\t\t\t\t$$ = (Node *) n;",
    "$$ = $3;","$$ = NULL;","CollateClause *n = makeNode(CollateClause);\n\n\t\t\t\t\tn->arg = NULL;\n\t\t\t\t\tn->collname = $2;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","$$ = NULL;","$$ = $2;","$$ = NULL;","ReplicaIdentityStmt *n = makeNode(ReplicaIdentityStmt);\n\n\t\t\t\t\tn->identity_type = REPLICA_IDENTITY_NOTHING;\n\t\t\t\t\tn->name = NULL;\n\t\t\t\t\t$$ = (Node *) n;","ReplicaIdentityStmt *n = makeNode(ReplicaIdentityStmt);\n\n\t\t\t\t\tn->identity_type = REPLICA_IDENTITY_FULL;\n\t\t\t\t\tn->name = NULL;\n\t\t\t\t\t$$ = (Node *) n;",
    "ReplicaIdentityStmt *n = makeNode(ReplicaIdentityStmt);\n\n\t\t\t\t\tn->identity_type = REPLICA_IDENTITY_DEFAULT;\n\t\t\t\t\tn->name = NULL;\n\t\t\t\t\t$$ = (Node *) n;","ReplicaIdentityStmt *n = makeNode(ReplicaIdentityStmt);\n\n\t\t\t\t\tn->identity_type = REPLICA_IDENTITY_INDEX;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = $2;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeDefElem($1, (Node *) $3, @1);",
    "$$ = makeDefElem($1, NULL, @1);","$$ = makeDefElemExtended($1, $3, (Node *) $5,\n\t\t\t\t\t\t\t\t\t\t\t DEFELEM_UNSPEC, @1);","$$ = makeDefElemExtended($1, $3, NULL, DEFELEM_UNSPEC, @1);","$$ = list_make1($1);","$$ = lappend($1, $2);","$$ = makeDefElem(\"restart\", NULL, @1);","$$ = makeDefElem(\"restart\", (Node *) $3, @1);","if (strcmp($2->defname, \"as\") == 0 ||\n\t\t\t\t\t\tstrcmp($2->defname, \"restart\") == 0 ||\n\t\t\t\t\t\tstrcmp($2->defname, \"owned_by\") == 0)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"sequence option \\\"%s\\\" not supported here\", $2->defname),\n\t\t\t\t\t\t\t\t parser_errposition(@2)));\n\t\t\t\t\t$$ = $2;",
    "$$ = makeDefElem(\"generated\", (Node *) makeInteger($3), @1);","ListCell   *lc;\n\t\t\t\t\tPartitionBoundSpec *n = makeNode(PartitionBoundSpec);\n\n\t\t\t\t\tn->strategy = PARTITION_STRATEGY_HASH;\n\t\t\t\t\tn->modulus = n->remainder = -1;\n\n\t\t\t\t\tforeach (lc, $5)\n\t\t\t\t\t{\n\t\t\t\t\t\tDefElem    *opt = lfirst_node(DefElem, lc);\n\n\t\t\t\t\t\tif (strcmp(opt->defname, \"modulus\") == 0)\n\t\t\t\t\t\t{\n\t\t\t\t\t\t\tif (n->modulus != -1)\n\t\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_DUPLICATE_OBJECT),\n\t\t\t\t\t\t\t\t\t\t errmsg(\"modulus for hash partition provided more than once\"),\n\t\t\t\t\t\t\t\t\t\t parser_errposition(opt->location)));\n\t\t\t\t\t\t\tn->modulus = defGetInt32(opt);\n\t\t\t\t\t\t}\n\t\t\t\t\t\telse if (strcmp(opt->defname, \"remainder\") == 0)\n\t\t\t\t\t\t{\n\t\t\t\t\t\t\tif (n->remainder != -1)\n\t\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_DUPLICATE_OBJECT),\n\t\t\t\t\t\t\t\t\t\t errmsg(\"remainder for hash partition provided more than once\"),\n\t\t\t\t\t\t\t\t\t\t parser_errposition(opt->location)));\n\t\t\t\t\t\t\tn->remainder = defGetInt32(opt);\n\t\t\t\t\t\t}\n\t\t\t\t\t\telse\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t errmsg(\"unrecognized hash partition bound specification \\\"%s\\\"\",\n\t\t\t\t\t\t\t\t\t\t\topt->defname),\n\t\t\t\t\t\t\t\t\t parser_errposition(opt->location)));\n\t\t\t\t\t}\n\n\t\t\t\t\tif (n->modulus == -1)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"modulus for hash partition must be specified\")));\n\t\t\t\t\tif (n->remainder == -1)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"remainder for hash partition must be specified\")));\n\n\t\t\t\t\tn->location = @3;\n\n\t\t\t\t\t$$ = n;","PartitionBoundSpec *n = makeNode(PartitionBoundSpec);\n\n\t\t\t\t\tn->strategy = PARTITION_STRATEGY_LIST;\n\t\t\t\t\tn->is_default = false;\n\t\t\t\t\tn->listdatums = $5;\n\t\t\t\t\tn->location = @3;\n\n\t\t\t\t\t$$ = n;","PartitionBoundSpec *n = makeNode(PartitionBoundSpec);\n\n\t\t\t\t\tn->strategy = PARTITION_STRATEGY_RANGE;\n\t\t\t\t\tn->is_default = false;\n\t\t\t\t\tn->lowerdatums = $5;\n\t\t\t\t\tn->upperdatums = $9;\n\t\t\t\t\tn->location = @3;\n\n\t\t\t\t\t$$ = n;","PartitionBoundSpec *n = makeNode(PartitionBoundSpec);\n\n\t\t\t\t\tn->is_default = true;\n\t\t\t\t\tn->location = @1;\n\n\t\t\t\t\t$$ = n;","$$ = makeDefElem($1, (Node *) makeInteger($2), @1);","$$ = list_make1($1);","$$ = lappend($1, $3);",
    "AlterTableStmt *n = makeNode(AlterTableStmt);\n\n\t\t\t\t\t/* can't use qualified_name, sigh */\n\t\t\t\t\tn->relation = makeRangeVarFromAnyName($3, @3, yyscanner);\n\t\t\t\t\tn->cmds = $4;\n\t\t\t\t\tn->objtype = OBJECT_TYPE;\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make1($1);","$$ = lappend($1, $3);","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_AddColumn;\n\t\t\t\t\tn->def = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropColumn;\n\t\t\t\t\tn->name = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\n\t\t\t\t\tn->subtype = AT_DropColumn;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableCmd *n = makeNode(AlterTableCmd);\n\t\t\t\t\tColumnDef *def = makeNode(ColumnDef);\n\n\t\t\t\t\tn->subtype = AT_AlterColumnType;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->def = (Node *) def;\n\t\t\t\t\tn->behavior = $8;\n\t\t\t\t\t/* We only use these fields of the ColumnDef node */\n\t\t\t\t\tdef->typeName = $6;\n\t\t\t\t\tdef->collClause = (CollateClause *) $7;\n\t\t\t\t\tdef->raw_default = NULL;\n\t\t\t\t\tdef->location = @3;\n\t\t\t\t\t$$ = (Node *) n;","ClosePortalStmt *n = makeNode(ClosePortalStmt);\n\n\t\t\t\t\tn->portalname = $2;\n\t\t\t\t\t$$ = (Node *) n;",
    "ClosePortalStmt *n = makeNode(ClosePortalStmt);\n\n\t\t\t\t\tn->portalname = NULL;\n\t\t\t\t\t$$ = (Node *) n;","CopyStmt *n = makeNode(CopyStmt);\n\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->query = NULL;\n\t\t\t\t\tn->attlist = $4;\n\t\t\t\t\tn->is_from = $5;\n\t\t\t\t\tn->is_program = $6;\n\t\t\t\t\tn->filename = $7;\n\t\t\t\t\tn->whereClause = $11;\n\n\t\t\t\t\tif (n->is_program && n->filename == NULL)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"STDIN/STDOUT not allowed with PROGRAM\"),\n\t\t\t\t\t\t\t\t parser_errposition(@8)));\n\n\t\t\t\t\tif (!n->is_from && n->whereClause != NULL)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"WHERE clause not allowed with COPY TO\"),\n\t\t\t\t\t\t\t\t parser_errposition(@11)));\n\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\t/* Concatenate user-supplied flags */\n\t\t\t\t\tif ($2)\n\t\t\t\t\t\tn->options = lappend(n->options, $2);\n\t\t\t\t\tif ($8)\n\t\t\t\t\t\tn->options = lappend(n->options, $8);\n\t\t\t\t\tif ($10)\n\t\t\t\t\t\tn->options = list_concat(n->options, $10);\n\t\t\t\t\t$$ = (Node *) n;","CopyStmt *n = makeNode(CopyStmt);\n\n\t\t\t\t\tn->relation = NULL;\n\t\t\t\t\tn->query = $3;\n\t\t\t\t\tn->attlist = NIL;\n\t\t\t\t\tn->is_from = false;\n\t\t\t\t\tn->is_program = $6;\n\t\t\t\t\tn->filename = $7;\n\t\t\t\t\tn->options = $9;\n\n\t\t\t\t\tif (n->is_program && n->filename == NULL)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"STDIN/STDOUT not allowed with PROGRAM\"),\n\t\t\t\t\t\t\t\t parser_errposition(@5)));\n\n\t\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;","$$ = true;","$$ = false;","$$ = $1;",
    "$$ = NULL;","$$ = NULL;","$$ = $1;","$$ = $2;","$$ = lappend($1, $2);","$$ = NIL;","$$ = makeDefElem(\"format\", (Node *) makeString(\"binary\"), @1);","$$ = makeDefElem(\"freeze\", (Node *) makeBoolean(true), @1);",
    "$$ = makeDefElem(\"delimiter\", (Node *) makeString($3), @1);","$$ = makeDefElem(\"null\", (Node *) makeString($3), @1);","$$ = makeDefElem(\"format\", (Node *) makeString(\"csv\"), @1);","$$ = makeDefElem(\"header\", (Node *) makeBoolean(true), @1);","$$ = makeDefElem(\"quote\", (Node *) makeString($3), @1);","$$ = makeDefElem(\"escape\", (Node *) makeString($3), @1);","$$ = makeDefElem(\"force_quote\", (Node *) $3, @1);","$$ = makeDefElem(\"force_quote\", (Node *) makeNode(A_Star), @1);",
    "$$ = makeDefElem(\"force_not_null\", (Node *) $4, @1);","$$ = makeDefElem(\"force_null\", (Node *) $3, @1);","$$ = makeDefElem(\"encoding\", (Node *) makeString($2), @1);","$$ = makeDefElem(\"format\", (Node *) makeString(\"binary\"), @1);","$$ = NULL;","$$ = makeDefElem(\"delimiter\", (Node *) makeString($3), @2);","$$ = NULL;","",
    "","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeDefElem($1, $2, @1);","$$ = (Node *) makeString($1);","$$ = (Node *) $1;","$$ = (Node *) makeNode(A_Star);","$$ = (Node *) $2;",
    "$$ = NULL;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = (Node *) makeString($1);","CreateStmt *n = makeNode(CreateStmt);\n\n\t\t\t\t\t$4->relpersistence = $2;\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->tableElts = $6;\n\t\t\t\t\tn->inhRelations = $8;\n\t\t\t\t\tn->partspec = $9;\n\t\t\t\t\tn->ofTypename = NULL;\n\t\t\t\t\tn->constraints = NIL;\n\t\t\t\t\tn->accessMethod = $10;\n\t\t\t\t\tn->options = $11;\n\t\t\t\t\tn->oncommit = $12;\n\t\t\t\t\tn->tablespacename = $13;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateStmt *n = makeNode(CreateStmt);\n\n\t\t\t\t\t$7->relpersistence = $2;\n\t\t\t\t\tn->relation = $7;\n\t\t\t\t\tn->tableElts = $9;\n\t\t\t\t\tn->inhRelations = $11;\n\t\t\t\t\tn->partspec = $12;\n\t\t\t\t\tn->ofTypename = NULL;\n\t\t\t\t\tn->constraints = NIL;\n\t\t\t\t\tn->accessMethod = $13;\n\t\t\t\t\tn->options = $14;\n\t\t\t\t\tn->oncommit = $15;\n\t\t\t\t\tn->tablespacename = $16;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;","CreateStmt *n = makeNode(CreateStmt);\n\n\t\t\t\t\t$4->relpersistence = $2;\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->tableElts = $7;\n\t\t\t\t\tn->inhRelations = NIL;\n\t\t\t\t\tn->partspec = $8;\n\t\t\t\t\tn->ofTypename = makeTypeNameFromNameList($6);\n\t\t\t\t\tn->ofTypename->location = @6;\n\t\t\t\t\tn->constraints = NIL;\n\t\t\t\t\tn->accessMethod = $9;\n\t\t\t\t\tn->options = $10;\n\t\t\t\t\tn->oncommit = $11;\n\t\t\t\t\tn->tablespacename = $12;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateStmt *n = makeNode(CreateStmt);\n\n\t\t\t\t\t$7->relpersistence = $2;\n\t\t\t\t\tn->relation = $7;\n\t\t\t\t\tn->tableElts = $10;\n\t\t\t\t\tn->inhRelations = NIL;\n\t\t\t\t\tn->partspec = $11;\n\t\t\t\t\tn->ofTypename = makeTypeNameFromNameList($9);\n\t\t\t\t\tn->ofTypename->location = @9;\n\t\t\t\t\tn->constraints = NIL;\n\t\t\t\t\tn->accessMethod = $12;\n\t\t\t\t\tn->options = $13;\n\t\t\t\t\tn->oncommit = $14;\n\t\t\t\t\tn->tablespacename = $15;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;",
    "CreateStmt *n = makeNode(CreateStmt);\n\n\t\t\t\t\t$4->relpersistence = $2;\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->tableElts = $8;\n\t\t\t\t\tn->inhRelations = list_make1($7);\n\t\t\t\t\tn->partbound = $9;\n\t\t\t\t\tn->partspec = $10;\n\t\t\t\t\tn->ofTypename = NULL;\n\t\t\t\t\tn->constraints = NIL;\n\t\t\t\t\tn->accessMethod = $11;\n\t\t\t\t\tn->options = $12;\n\t\t\t\t\tn->oncommit = $13;\n\t\t\t\t\tn->tablespacename = $14;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateStmt *n = makeNode(CreateStmt);\n\n\t\t\t\t\t$7->relpersistence = $2;\n\t\t\t\t\tn->relation = $7;\n\t\t\t\t\tn->tableElts = $11;\n\t\t\t\t\tn->inhRelations = list_make1($10);\n\t\t\t\t\tn->partbound = $12;\n\t\t\t\t\tn->partspec = $13;\n\t\t\t\t\tn->ofTypename = NULL;\n\t\t\t\t\tn->constraints = NIL;\n\t\t\t\t\tn->accessMethod = $14;\n\t\t\t\t\tn->options = $15;\n\t\t\t\t\tn->oncommit = $16;\n\t\t\t\t\tn->tablespacename = $17;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;","$$ = RELPERSISTENCE_TEMP;","$$ = RELPERSISTENCE_TEMP;","$$ = RELPERSISTENCE_TEMP;","$$ = RELPERSISTENCE_TEMP;","ereport(WARNING,\n\t\t\t\t\t\t\t(errmsg(\"GLOBAL is deprecated in temporary table creation\"),\n\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t$$ = RELPERSISTENCE_TEMP;","ereport(WARNING,\n\t\t\t\t\t\t\t(errmsg(\"GLOBAL is deprecated in temporary table creation\"),\n\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t$$ = RELPERSISTENCE_TEMP;",
    "$$ = RELPERSISTENCE_UNLOGGED;","$$ = RELPERSISTENCE_PERMANENT;","$$ = $1;","$$ = NIL;","$$ = $2;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $3);",
    "$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = $1;","$$ = $1;","$$ = $1;","$$ = $1;","$$ = $1;","ColumnDef *n = makeNode(ColumnDef);\n\n\t\t\t\t\tn->colname = $1;\n\t\t\t\t\tn->typeName = $2;\n\t\t\t\t\tn->storage_name = $3;\n\t\t\t\t\tn->compression = $4;\n\t\t\t\t\tn->inhcount = 0;\n\t\t\t\t\tn->is_local = true;\n\t\t\t\t\tn->is_not_null = false;\n\t\t\t\t\tn->is_from_type = false;\n\t\t\t\t\tn->storage = 0;\n\t\t\t\t\tn->raw_default = NULL;\n\t\t\t\t\tn->cooked_default = NULL;\n\t\t\t\t\tn->collOid = InvalidOid;\n\t\t\t\t\tn->fdwoptions = $5;\n\t\t\t\t\tSplitColQualList($6, &n->constraints, &n->collClause,\n\t\t\t\t\t\t\t\t\t yyscanner);\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;",
    "ColumnDef *n = makeNode(ColumnDef);\n\n\t\t\t\t\tn->colname = $1;\n\t\t\t\t\tn->typeName = NULL;\n\t\t\t\t\tn->inhcount = 0;\n\t\t\t\t\tn->is_local = true;\n\t\t\t\t\tn->is_not_null = false;\n\t\t\t\t\tn->is_from_type = false;\n\t\t\t\t\tn->storage = 0;\n\t\t\t\t\tn->raw_default = NULL;\n\t\t\t\t\tn->cooked_default = NULL;\n\t\t\t\t\tn->collOid = InvalidOid;\n\t\t\t\t\tSplitColQualList($2, &n->constraints, &n->collClause,\n\t\t\t\t\t\t\t\t\t yyscanner);\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","ColumnDef *n = makeNode(ColumnDef);\n\n\t\t\t\t\tn->colname = $1;\n\t\t\t\t\tn->typeName = NULL;\n\t\t\t\t\tn->inhcount = 0;\n\t\t\t\t\tn->is_local = true;\n\t\t\t\t\tn->is_not_null = false;\n\t\t\t\t\tn->is_from_type = false;\n\t\t\t\t\tn->storage = 0;\n\t\t\t\t\tn->raw_default = NULL;\n\t\t\t\t\tn->cooked_default = NULL;\n\t\t\t\t\tn->collOid = InvalidOid;\n\t\t\t\t\tSplitColQualList($4, &n->constraints, &n->collClause,\n\t\t\t\t\t\t\t\t\t yyscanner);\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = pstrdup(\"default\");","$$ = $1;","$$ = NULL;","$$ = $2;","$$ = pstrdup(\"default\");",
    "$$ = $1;","$$ = NULL;","$$ = lappend($1, $2);","$$ = NIL;","Constraint *n = castNode(Constraint, $3);\n\n\t\t\t\t\tn->conname = $2;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1;","$$ = $1;","/*\n\t\t\t\t\t * Note: the CollateClause is momentarily included in\n\t\t\t\t\t * the list built by ColQualList, but we split it out\n\t\t\t\t\t * again in SplitColQualList.\n\t\t\t\t\t */\n\t\t\t\t\tCollateClause *n = makeNode(CollateClause);\n\n\t\t\t\t\tn->arg = NULL;\n\t\t\t\t\tn->collname = $2;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;",
    "Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_NOTNULL;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_NULL;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_UNIQUE;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->nulls_not_distinct = !$2;\n\t\t\t\t\tn->keys = NULL;\n\t\t\t\t\tn->options = $3;\n\t\t\t\t\tn->indexname = NULL;\n\t\t\t\t\tn->indexspace = $4;\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_PRIMARY;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->keys = NULL;\n\t\t\t\t\tn->options = $3;\n\t\t\t\t\tn->indexname = NULL;\n\t\t\t\t\tn->indexspace = $4;\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_CHECK;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->is_no_inherit = $5;\n\t\t\t\t\tn->raw_expr = $3;\n\t\t\t\t\tn->cooked_expr = NULL;\n\t\t\t\t\tn->skip_validation = false;\n\t\t\t\t\tn->initially_valid = true;\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_DEFAULT;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->raw_expr = $2;\n\t\t\t\t\tn->cooked_expr = NULL;\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_IDENTITY;\n\t\t\t\t\tn->generated_when = $2;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_GENERATED;\n\t\t\t\t\tn->generated_when = $2;\n\t\t\t\t\tn->raw_expr = $5;\n\t\t\t\t\tn->cooked_expr = NULL;\n\t\t\t\t\tn->location = @1;\n\n\t\t\t\t\t/*\n\t\t\t\t\t * Can't do this in the grammar because of shift/reduce\n\t\t\t\t\t * conflicts.  (IDENTITY allows both ALWAYS and BY\n\t\t\t\t\t * DEFAULT, but generated columns only allow ALWAYS.)  We\n\t\t\t\t\t * can also give a more useful error message and location.\n\t\t\t\t\t */\n\t\t\t\t\tif ($2 != ATTRIBUTE_IDENTITY_ALWAYS)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"for a generated column, GENERATED ALWAYS must be specified\"),\n\t\t\t\t\t\t\t\t parser_errposition(@2)));\n\n\t\t\t\t\t$$ = (Node *) n;",
    "Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_FOREIGN;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->pktable = $2;\n\t\t\t\t\tn->fk_attrs = NIL;\n\t\t\t\t\tn->pk_attrs = $3;\n\t\t\t\t\tn->fk_matchtype = $4;\n\t\t\t\t\tn->fk_upd_action = ($5)->updateAction->action;\n\t\t\t\t\tn->fk_del_action = ($5)->deleteAction->action;\n\t\t\t\t\tn->fk_del_set_cols = ($5)->deleteAction->cols;\n\t\t\t\t\tn->skip_validation = false;\n\t\t\t\t\tn->initially_valid = true;\n\t\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;","$$ = true;","$$ = ATTRIBUTE_IDENTITY_ALWAYS;","$$ = ATTRIBUTE_IDENTITY_BY_DEFAULT;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_ATTR_DEFERRABLE;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_ATTR_NOT_DEFERRABLE;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;",
    "Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_ATTR_DEFERRED;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_ATTR_IMMEDIATE;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","TableLikeClause *n = makeNode(TableLikeClause);\n\n\t\t\t\t\tn->relation = $2;\n\t\t\t\t\tn->options = $3;\n\t\t\t\t\tn->relationOid = InvalidOid;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1 | $3;","$$ = $1 & ~$3;","$$ = 0;","$$ = CREATE_TABLE_LIKE_COMMENTS;","$$ = CREATE_TABLE_LIKE_COMPRESSION;",
    "$$ = CREATE_TABLE_LIKE_CONSTRAINTS;","$$ = CREATE_TABLE_LIKE_DEFAULTS;","$$ = CREATE_TABLE_LIKE_IDENTITY;","$$ = CREATE_TABLE_LIKE_GENERATED;","$$ = CREATE_TABLE_LIKE_INDEXES;","$$ = CREATE_TABLE_LIKE_STATISTICS;","$$ = CREATE_TABLE_LIKE_STORAGE;","$$ = CREATE_TABLE_LIKE_ALL;",
    "Constraint *n = castNode(Constraint, $3);\n\n\t\t\t\t\tn->conname = $2;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_CHECK;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->raw_expr = $3;\n\t\t\t\t\tn->cooked_expr = NULL;\n\t\t\t\t\tprocessCASbits($5, @5, \"CHECK\",\n\t\t\t\t\t\t\t\t   NULL, NULL, &n->skip_validation,\n\t\t\t\t\t\t\t\t   &n->is_no_inherit, yyscanner);\n\t\t\t\t\tn->initially_valid = !n->skip_validation;\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_UNIQUE;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->nulls_not_distinct = !$2;\n\t\t\t\t\tn->keys = $4;\n\t\t\t\t\tn->including = $6;\n\t\t\t\t\tn->options = $7;\n\t\t\t\t\tn->indexname = NULL;\n\t\t\t\t\tn->indexspace = $8;\n\t\t\t\t\tprocessCASbits($9, @9, \"UNIQUE\",\n\t\t\t\t\t\t\t\t   &n->deferrable, &n->initdeferred, NULL,\n\t\t\t\t\t\t\t\t   NULL, yyscanner);\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_UNIQUE;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->keys = NIL;\n\t\t\t\t\tn->including = NIL;\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\tn->indexname = $2;\n\t\t\t\t\tn->indexspace = NULL;\n\t\t\t\t\tprocessCASbits($3, @3, \"UNIQUE\",\n\t\t\t\t\t\t\t\t   &n->deferrable, &n->initdeferred, NULL,\n\t\t\t\t\t\t\t\t   NULL, yyscanner);\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_PRIMARY;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->keys = $4;\n\t\t\t\t\tn->including = $6;\n\t\t\t\t\tn->options = $7;\n\t\t\t\t\tn->indexname = NULL;\n\t\t\t\t\tn->indexspace = $8;\n\t\t\t\t\tprocessCASbits($9, @9, \"PRIMARY KEY\",\n\t\t\t\t\t\t\t\t   &n->deferrable, &n->initdeferred, NULL,\n\t\t\t\t\t\t\t\t   NULL, yyscanner);\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_PRIMARY;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->keys = NIL;\n\t\t\t\t\tn->including = NIL;\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\tn->indexname = $3;\n\t\t\t\t\tn->indexspace = NULL;\n\t\t\t\t\tprocessCASbits($4, @4, \"PRIMARY KEY\",\n\t\t\t\t\t\t\t\t   &n->deferrable, &n->initdeferred, NULL,\n\t\t\t\t\t\t\t\t   NULL, yyscanner);\n\t\t\t\t\t$$ = (Node *) n;","Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_EXCLUSION;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->access_method = $2;\n\t\t\t\t\tn->exclusions = $4;\n\t\t\t\t\tn->including = $6;\n\t\t\t\t\tn->options = $7;\n\t\t\t\t\tn->indexname = NULL;\n\t\t\t\t\tn->indexspace = $8;\n\t\t\t\t\tn->where_clause = $9;\n\t\t\t\t\tprocessCASbits($10, @10, \"EXCLUDE\",\n\t\t\t\t\t\t\t\t   &n->deferrable, &n->initdeferred, NULL,\n\t\t\t\t\t\t\t\t   NULL, yyscanner);\n\t\t\t\t\t$$ = (Node *) n;",
    "Constraint *n = makeNode(Constraint);\n\n\t\t\t\t\tn->contype = CONSTR_FOREIGN;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\tn->pktable = $7;\n\t\t\t\t\tn->fk_attrs = $4;\n\t\t\t\t\tn->pk_attrs = $8;\n\t\t\t\t\tn->fk_matchtype = $9;\n\t\t\t\t\tn->fk_upd_action = ($10)->updateAction->action;\n\t\t\t\t\tn->fk_del_action = ($10)->deleteAction->action;\n\t\t\t\t\tn->fk_del_set_cols = ($10)->deleteAction->cols;\n\t\t\t\t\tprocessCASbits($11, @11, \"FOREIGN KEY\",\n\t\t\t\t\t\t\t\t   &n->deferrable, &n->initdeferred,\n\t\t\t\t\t\t\t\t   &n->skip_validation, NULL,\n\t\t\t\t\t\t\t\t   yyscanner);\n\t\t\t\t\tn->initially_valid = !n->skip_validation;\n\t\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;","$$ = $2;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = (Node *) makeString($1);",
    "$$ = $3;","$$ = NIL;","$$ = FKCONSTR_MATCH_FULL;","ereport(ERROR,\n\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t errmsg(\"MATCH PARTIAL not yet implemented\"),\n\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t$$ = FKCONSTR_MATCH_PARTIAL;","$$ = FKCONSTR_MATCH_SIMPLE;","$$ = FKCONSTR_MATCH_SIMPLE;","$$ = list_make1($1);","$$ = lappend($1, $3);",
    "$$ = list_make2($1, $3);","$$ = list_make2($1, $5);","$$ = $3;","$$ = NULL;","KeyActions *n = palloc(sizeof(KeyActions));\n\n\t\t\t\t\tn->updateAction = $1;\n\t\t\t\t\tn->deleteAction = palloc(sizeof(KeyAction));\n\t\t\t\t\tn->deleteAction->action = FKCONSTR_ACTION_NOACTION;\n\t\t\t\t\tn->deleteAction->cols = NIL;\n\t\t\t\t\t$$ = n;","KeyActions *n = palloc(sizeof(KeyActions));\n\n\t\t\t\t\tn->updateAction = palloc(sizeof(KeyAction));\n\t\t\t\t\tn->updateAction->action = FKCONSTR_ACTION_NOACTION;\n\t\t\t\t\tn->updateAction->cols = NIL;\n\t\t\t\t\tn->deleteAction = $1;\n\t\t\t\t\t$$ = n;","KeyActions *n = palloc(sizeof(KeyActions));\n\n\t\t\t\t\tn->updateAction = $1;\n\t\t\t\t\tn->deleteAction = $2;\n\t\t\t\t\t$$ = n;","KeyActions *n = palloc(sizeof(KeyActions));\n\n\t\t\t\t\tn->updateAction = $2;\n\t\t\t\t\tn->deleteAction = $1;\n\t\t\t\t\t$$ = n;",
    "KeyActions *n = palloc(sizeof(KeyActions));\n\n\t\t\t\t\tn->updateAction = palloc(sizeof(KeyAction));\n\t\t\t\t\tn->updateAction->action = FKCONSTR_ACTION_NOACTION;\n\t\t\t\t\tn->updateAction->cols = NIL;\n\t\t\t\t\tn->deleteAction = palloc(sizeof(KeyAction));\n\t\t\t\t\tn->deleteAction->action = FKCONSTR_ACTION_NOACTION;\n\t\t\t\t\tn->deleteAction->cols = NIL;\n\t\t\t\t\t$$ = n;","if (($3)->cols)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t\t errmsg(\"a column list with %s is only supported for ON DELETE actions\",\n\t\t\t\t\t\t\t\t\t\t($3)->action == FKCONSTR_ACTION_SETNULL ? \"SET NULL\" : \"SET DEFAULT\"),\n\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t$$ = $3;","$$ = $3;","KeyAction *n = palloc(sizeof(KeyAction));\n\n\t\t\t\t\tn->action = FKCONSTR_ACTION_NOACTION;\n\t\t\t\t\tn->cols = NIL;\n\t\t\t\t\t$$ = n;","KeyAction *n = palloc(sizeof(KeyAction));\n\n\t\t\t\t\tn->action = FKCONSTR_ACTION_RESTRICT;\n\t\t\t\t\tn->cols = NIL;\n\t\t\t\t\t$$ = n;","KeyAction *n = palloc(sizeof(KeyAction));\n\n\t\t\t\t\tn->action = FKCONSTR_ACTION_CASCADE;\n\t\t\t\t\tn->cols = NIL;\n\t\t\t\t\t$$ = n;","KeyAction *n = palloc(sizeof(KeyAction));\n\n\t\t\t\t\tn->action = FKCONSTR_ACTION_SETNULL;\n\t\t\t\t\tn->cols = $3;\n\t\t\t\t\t$$ = n;","KeyAction *n = palloc(sizeof(KeyAction));\n\n\t\t\t\t\tn->action = FKCONSTR_ACTION_SETDEFAULT;\n\t\t\t\t\tn->cols = $3;\n\t\t\t\t\t$$ = n;",
    "$$ = $3;","$$ = NIL;","$$ = $1;","$$ = NULL;","PartitionSpec *n = makeNode(PartitionSpec);\n\n\t\t\t\t\tn->strategy = parsePartitionStrategy($3);\n\t\t\t\t\tn->partParams = $5;\n\t\t\t\t\tn->location = @1;\n\n\t\t\t\t\t$$ = n;","$$ = list_make1($1);","$$ = lappend($1, $3);","PartitionElem *n = makeNode(PartitionElem);\n\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\tn->expr = NULL;\n\t\t\t\t\tn->collation = $2;\n\t\t\t\t\tn->opclass = $3;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = n;",
    "PartitionElem *n = makeNode(PartitionElem);\n\n\t\t\t\t\tn->name = NULL;\n\t\t\t\t\tn->expr = $1;\n\t\t\t\t\tn->collation = $2;\n\t\t\t\t\tn->opclass = $3;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = n;","PartitionElem *n = makeNode(PartitionElem);\n\n\t\t\t\t\tn->name = NULL;\n\t\t\t\t\tn->expr = $2;\n\t\t\t\t\tn->collation = $4;\n\t\t\t\t\tn->opclass = $5;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = n;","$$ = $2;","$$ = NULL;","$$ = $2;","$$ = NIL;","$$ = NIL;","$$ = ONCOMMIT_DROP;",
    "$$ = ONCOMMIT_DELETE_ROWS;","$$ = ONCOMMIT_PRESERVE_ROWS;","$$ = ONCOMMIT_NOOP;","$$ = $2;","$$ = NULL;","$$ = $4;","$$ = NULL;","$$ = $3;",
    "CreateStatsStmt *n = makeNode(CreateStatsStmt);\n\n\t\t\t\t\tn->defnames = $3;\n\t\t\t\t\tn->stat_types = $4;\n\t\t\t\t\tn->exprs = $6;\n\t\t\t\t\tn->relations = $8;\n\t\t\t\t\tn->stxcomment = NULL;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateStatsStmt *n = makeNode(CreateStatsStmt);\n\n\t\t\t\t\tn->defnames = $6;\n\t\t\t\t\tn->stat_types = $7;\n\t\t\t\t\tn->exprs = $9;\n\t\t\t\t\tn->relations = $11;\n\t\t\t\t\tn->stxcomment = NULL;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeNode(StatsElem);\n\t\t\t\t\t$$->name = $1;\n\t\t\t\t\t$$->expr = NULL;","$$ = makeNode(StatsElem);\n\t\t\t\t\t$$->name = NULL;\n\t\t\t\t\t$$->expr = $1;","$$ = makeNode(StatsElem);\n\t\t\t\t\t$$->name = NULL;\n\t\t\t\t\t$$->expr = $2;","AlterStatsStmt *n = makeNode(AlterStatsStmt);\n\n\t\t\t\t\tn->defnames = $3;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->stxstattarget = $6;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterStatsStmt *n = makeNode(AlterStatsStmt);\n\n\t\t\t\t\tn->defnames = $5;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->stxstattarget = $8;\n\t\t\t\t\t$$ = (Node *) n;","CreateTableAsStmt *ctas = makeNode(CreateTableAsStmt);\n\n\t\t\t\t\tctas->query = $6;\n\t\t\t\t\tctas->into = $4;\n\t\t\t\t\tctas->objtype = OBJECT_TABLE;\n\t\t\t\t\tctas->is_select_into = false;\n\t\t\t\t\tctas->if_not_exists = false;\n\t\t\t\t\t/* cram additional flags into the IntoClause */\n\t\t\t\t\t$4->rel->relpersistence = $2;\n\t\t\t\t\t$4->skipData = !($7);\n\t\t\t\t\t$$ = (Node *) ctas;","CreateTableAsStmt *ctas = makeNode(CreateTableAsStmt);\n\n\t\t\t\t\tctas->query = $9;\n\t\t\t\t\tctas->into = $7;\n\t\t\t\t\tctas->objtype = OBJECT_TABLE;\n\t\t\t\t\tctas->is_select_into = false;\n\t\t\t\t\tctas->if_not_exists = true;\n\t\t\t\t\t/* cram additional flags into the IntoClause */\n\t\t\t\t\t$7->rel->relpersistence = $2;\n\t\t\t\t\t$7->skipData = !($10);\n\t\t\t\t\t$$ = (Node *) ctas;","$$ = makeNode(IntoClause);\n\t\t\t\t\t$$->rel = $1;\n\t\t\t\t\t$$->colNames = $2;\n\t\t\t\t\t$$->accessMethod = $3;\n\t\t\t\t\t$$->options = $4;\n\t\t\t\t\t$$->onCommit = $5;\n\t\t\t\t\t$$->tableSpaceName = $6;\n\t\t\t\t\t$$->viewQuery = NULL;\n\t\t\t\t\t$$->skipData = false;\t\t/* might get changed later */","$$ = true;","$$ = false;","$$ = true;","CreateTableAsStmt *ctas = makeNode(CreateTableAsStmt);\n\n\t\t\t\t\tctas->query = $7;\n\t\t\t\t\tctas->into = $5;\n\t\t\t\t\tctas->objtype = OBJECT_MATVIEW;\n\t\t\t\t\tctas->is_select_into = false;\n\t\t\t\t\tctas->if_not_exists = false;\n\t\t\t\t\t/* cram additional flags into the IntoClause */\n\t\t\t\t\t$5->rel->relpersistence = $2;\n\t\t\t\t\t$5->skipData = !($8);\n\t\t\t\t\t$$ = (Node *) ctas;",
    "CreateTableAsStmt *ctas = makeNode(CreateTableAsStmt);\n\n\t\t\t\t\tctas->query = $10;\n\t\t\t\t\tctas->into = $8;\n\t\t\t\t\tctas->objtype = OBJECT_MATVIEW;\n\t\t\t\t\tctas->is_select_into = false;\n\t\t\t\t\tctas->if_not_exists = true;\n\t\t\t\t\t/* cram additional flags into the IntoClause */\n\t\t\t\t\t$8->rel->relpersistence = $2;\n\t\t\t\t\t$8->skipData = !($11);\n\t\t\t\t\t$$ = (Node *) ctas;","$$ = makeNode(IntoClause);\n\t\t\t\t\t$$->rel = $1;\n\t\t\t\t\t$$->colNames = $2;\n\t\t\t\t\t$$->accessMethod = $3;\n\t\t\t\t\t$$->options = $4;\n\t\t\t\t\t$$->onCommit = ONCOMMIT_NOOP;\n\t\t\t\t\t$$->tableSpaceName = $5;\n\t\t\t\t\t$$->viewQuery = NULL;\t\t/* filled at analysis time */\n\t\t\t\t\t$$->skipData = false;\t\t/* might get changed later */","$$ = RELPERSISTENCE_UNLOGGED;","$$ = RELPERSISTENCE_PERMANENT;","RefreshMatViewStmt *n = makeNode(RefreshMatViewStmt);\n\n\t\t\t\t\tn->concurrent = $4;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->skipData = !($6);\n\t\t\t\t\t$$ = (Node *) n;","CreateSeqStmt *n = makeNode(CreateSeqStmt);\n\n\t\t\t\t\t$4->relpersistence = $2;\n\t\t\t\t\tn->sequence = $4;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\tn->ownerId = InvalidOid;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateSeqStmt *n = makeNode(CreateSeqStmt);\n\n\t\t\t\t\t$7->relpersistence = $2;\n\t\t\t\t\tn->sequence = $7;\n\t\t\t\t\tn->options = $8;\n\t\t\t\t\tn->ownerId = InvalidOid;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterSeqStmt *n = makeNode(AlterSeqStmt);\n\n\t\t\t\t\tn->sequence = $3;\n\t\t\t\t\tn->options = $4;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterSeqStmt *n = makeNode(AlterSeqStmt);\n\n\t\t\t\t\tn->sequence = $5;\n\t\t\t\t\tn->options = $6;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1;","$$ = NIL;","$$ = $2;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $2);","$$ = makeDefElem(\"as\", (Node *) $2, @1);",
    "$$ = makeDefElem(\"cache\", (Node *) $2, @1);","$$ = makeDefElem(\"cycle\", (Node *) makeBoolean(true), @1);","$$ = makeDefElem(\"cycle\", (Node *) makeBoolean(false), @1);","$$ = makeDefElem(\"increment\", (Node *) $3, @1);","$$ = makeDefElem(\"logged\", NULL, @1);","$$ = makeDefElem(\"maxvalue\", (Node *) $2, @1);","$$ = makeDefElem(\"minvalue\", (Node *) $2, @1);","$$ = makeDefElem(\"maxvalue\", NULL, @1);",
    "$$ = makeDefElem(\"minvalue\", NULL, @1);","$$ = makeDefElem(\"owned_by\", (Node *) $3, @1);","$$ = makeDefElem(\"sequence_name\", (Node *) $3, @1);","$$ = makeDefElem(\"start\", (Node *) $3, @1);","$$ = makeDefElem(\"restart\", NULL, @1);","$$ = makeDefElem(\"restart\", (Node *) $3, @1);","$$ = makeDefElem(\"unlogged\", NULL, @1);","",
    "","$$ = (Node *) makeFloat($1);","$$ = (Node *) makeFloat($2);","Float\t   *f = makeFloat($2);\n\n\t\t\t\t\tdoNegateFloat(f);\n\t\t\t\t\t$$ = (Node *) f;","$$ = (Node *) makeInteger($1);","$$ = list_make1($1);","$$ = lappend($1, $3);","/*\n\t\t\t\t * We now interpret parameterless CREATE LANGUAGE as\n\t\t\t\t * CREATE EXTENSION.  \"OR REPLACE\" is silently translated\n\t\t\t\t * to \"IF NOT EXISTS\", which isn't quite the same, but\n\t\t\t\t * seems more useful than throwing an error.  We just\n\t\t\t\t * ignore TRUSTED, as the previous code would have too.\n\t\t\t\t */\n\t\t\t\tCreateExtensionStmt *n = makeNode(CreateExtensionStmt);\n\n\t\t\t\tn->if_not_exists = $2;\n\t\t\t\tn->extname = $6;\n\t\t\t\tn->options = NIL;\n\t\t\t\t$$ = (Node *) n;",
    "CreatePLangStmt *n = makeNode(CreatePLangStmt);\n\n\t\t\t\tn->replace = $2;\n\t\t\t\tn->plname = $6;\n\t\t\t\tn->plhandler = $8;\n\t\t\t\tn->plinline = $9;\n\t\t\t\tn->plvalidator = $10;\n\t\t\t\tn->pltrusted = $3;\n\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;","$$ = list_make1(makeString($1));","$$ = lcons(makeString($1), $2);","$$ = $2;","$$ = NIL;","$$ = $2;",
    "$$ = NIL;","$$ = $1;","$$ = NIL;","","","CreateTableSpaceStmt *n = makeNode(CreateTableSpaceStmt);\n\n\t\t\t\t\tn->tablespacename = $3;\n\t\t\t\t\tn->owner = $4;\n\t\t\t\t\tn->location = $6;\n\t\t\t\t\tn->options = $7;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = NULL;",
    "DropTableSpaceStmt *n = makeNode(DropTableSpaceStmt);\n\n\t\t\t\t\tn->tablespacename = $3;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","DropTableSpaceStmt *n = makeNode(DropTableSpaceStmt);\n\n\t\t\t\t\tn->tablespacename = $5;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","CreateExtensionStmt *n = makeNode(CreateExtensionStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;","CreateExtensionStmt *n = makeNode(CreateExtensionStmt);\n\n\t\t\t\t\tn->extname = $6;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\tn->options = $8;\n\t\t\t\t\t$$ = (Node *) n;","$$ = lappend($1, $2);","$$ = NIL;","$$ = makeDefElem(\"schema\", (Node *) makeString($2), @1);","$$ = makeDefElem(\"new_version\", (Node *) makeString($2), @1);",
    "ereport(ERROR,\n\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t errmsg(\"CREATE EXTENSION ... FROM is no longer supported\"),\n\t\t\t\t\t\t\t parser_errposition(@1)));","$$ = makeDefElem(\"cascade\", (Node *) makeBoolean(true), @1);","AlterExtensionStmt *n = makeNode(AlterExtensionStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;","$$ = lappend($1, $2);","$$ = NIL;","$$ = makeDefElem(\"new_version\", (Node *) makeString($2), @1);","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = $5;\n\t\t\t\t\tn->object = (Node *) makeString($6);\n\t\t\t\t\t$$ = (Node *) n;","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = $5;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_AGGREGATE;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_CAST;\n\t\t\t\t\tn->object = (Node *) list_make2($7, $9);\n\t\t\t\t\t$$ = (Node *) n;","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_DOMAIN;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_FUNCTION;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_OPERATOR;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_OPCLASS;\n\t\t\t\t\tn->object = (Node *) lcons(makeString($9), $7);\n\t\t\t\t\t$$ = (Node *) n;","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_OPFAMILY;\n\t\t\t\t\tn->object = (Node *) lcons(makeString($9), $7);\n\t\t\t\t\t$$ = (Node *) n;","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_PROCEDURE;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_ROUTINE;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_TRANSFORM;\n\t\t\t\t\tn->object = (Node *) list_make2($7, makeString($9));\n\t\t\t\t\t$$ = (Node *) n;","AlterExtensionContentsStmt *n = makeNode(AlterExtensionContentsStmt);\n\n\t\t\t\t\tn->extname = $3;\n\t\t\t\t\tn->action = $4;\n\t\t\t\t\tn->objtype = OBJECT_TYPE;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\t$$ = (Node *) n;","CreateFdwStmt *n = makeNode(CreateFdwStmt);\n\n\t\t\t\t\tn->fdwname = $5;\n\t\t\t\t\tn->func_options = $6;\n\t\t\t\t\tn->options = $7;\n\t\t\t\t\t$$ = (Node *) n;","$$ = makeDefElem(\"handler\", (Node *) $2, @1);","$$ = makeDefElem(\"handler\", NULL, @1);","$$ = makeDefElem(\"validator\", (Node *) $2, @1);","$$ = makeDefElem(\"validator\", NULL, @1);",
    "$$ = list_make1($1);","$$ = lappend($1, $2);","$$ = $1;","$$ = NIL;","AlterFdwStmt *n = makeNode(AlterFdwStmt);\n\n\t\t\t\t\tn->fdwname = $5;\n\t\t\t\t\tn->func_options = $6;\n\t\t\t\t\tn->options = $7;\n\t\t\t\t\t$$ = (Node *) n;","AlterFdwStmt *n = makeNode(AlterFdwStmt);\n\n\t\t\t\t\tn->fdwname = $5;\n\t\t\t\t\tn->func_options = $6;\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $3;","$$ = NIL;",
    "$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = $3;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = $1;","$$ = $2;\n\t\t\t\t\t$$->defaction = DEFELEM_SET;","$$ = $2;\n\t\t\t\t\t$$->defaction = DEFELEM_ADD;",
    "$$ = makeDefElemExtended(NULL, $2, NULL, DEFELEM_DROP, @2);","$$ = makeDefElem($1, $2, @1);","$$ = $1;","$$ = (Node *) makeString($1);","CreateForeignServerStmt *n = makeNode(CreateForeignServerStmt);\n\n\t\t\t\t\tn->servername = $3;\n\t\t\t\t\tn->servertype = $4;\n\t\t\t\t\tn->version = $5;\n\t\t\t\t\tn->fdwname = $9;\n\t\t\t\t\tn->options = $10;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateForeignServerStmt *n = makeNode(CreateForeignServerStmt);\n\n\t\t\t\t\tn->servername = $6;\n\t\t\t\t\tn->servertype = $7;\n\t\t\t\t\tn->version = $8;\n\t\t\t\t\tn->fdwname = $12;\n\t\t\t\t\tn->options = $13;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = NULL;",
    "$$ = $2;","$$ = NULL;","$$ = $1;","$$ = NULL;","AlterForeignServerStmt *n = makeNode(AlterForeignServerStmt);\n\n\t\t\t\t\tn->servername = $3;\n\t\t\t\t\tn->version = $4;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\tn->has_version = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterForeignServerStmt *n = makeNode(AlterForeignServerStmt);\n\n\t\t\t\t\tn->servername = $3;\n\t\t\t\t\tn->version = $4;\n\t\t\t\t\tn->has_version = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterForeignServerStmt *n = makeNode(AlterForeignServerStmt);\n\n\t\t\t\t\tn->servername = $3;\n\t\t\t\t\tn->options = $4;\n\t\t\t\t\t$$ = (Node *) n;","CreateForeignTableStmt *n = makeNode(CreateForeignTableStmt);\n\n\t\t\t\t\t$4->relpersistence = RELPERSISTENCE_PERMANENT;\n\t\t\t\t\tn->base.relation = $4;\n\t\t\t\t\tn->base.tableElts = $6;\n\t\t\t\t\tn->base.inhRelations = $8;\n\t\t\t\t\tn->base.ofTypename = NULL;\n\t\t\t\t\tn->base.constraints = NIL;\n\t\t\t\t\tn->base.options = NIL;\n\t\t\t\t\tn->base.oncommit = ONCOMMIT_NOOP;\n\t\t\t\t\tn->base.tablespacename = NULL;\n\t\t\t\t\tn->base.if_not_exists = false;\n\t\t\t\t\t/* FDW-specific data */\n\t\t\t\t\tn->servername = $10;\n\t\t\t\t\tn->options = $11;\n\t\t\t\t\t$$ = (Node *) n;",
    "CreateForeignTableStmt *n = makeNode(CreateForeignTableStmt);\n\n\t\t\t\t\t$7->relpersistence = RELPERSISTENCE_PERMANENT;\n\t\t\t\t\tn->base.relation = $7;\n\t\t\t\t\tn->base.tableElts = $9;\n\t\t\t\t\tn->base.inhRelations = $11;\n\t\t\t\t\tn->base.ofTypename = NULL;\n\t\t\t\t\tn->base.constraints = NIL;\n\t\t\t\t\tn->base.options = NIL;\n\t\t\t\t\tn->base.oncommit = ONCOMMIT_NOOP;\n\t\t\t\t\tn->base.tablespacename = NULL;\n\t\t\t\t\tn->base.if_not_exists = true;\n\t\t\t\t\t/* FDW-specific data */\n\t\t\t\t\tn->servername = $13;\n\t\t\t\t\tn->options = $14;\n\t\t\t\t\t$$ = (Node *) n;","CreateForeignTableStmt *n = makeNode(CreateForeignTableStmt);\n\n\t\t\t\t\t$4->relpersistence = RELPERSISTENCE_PERMANENT;\n\t\t\t\t\tn->base.relation = $4;\n\t\t\t\t\tn->base.inhRelations = list_make1($7);\n\t\t\t\t\tn->base.tableElts = $8;\n\t\t\t\t\tn->base.partbound = $9;\n\t\t\t\t\tn->base.ofTypename = NULL;\n\t\t\t\t\tn->base.constraints = NIL;\n\t\t\t\t\tn->base.options = NIL;\n\t\t\t\t\tn->base.oncommit = ONCOMMIT_NOOP;\n\t\t\t\t\tn->base.tablespacename = NULL;\n\t\t\t\t\tn->base.if_not_exists = false;\n\t\t\t\t\t/* FDW-specific data */\n\t\t\t\t\tn->servername = $11;\n\t\t\t\t\tn->options = $12;\n\t\t\t\t\t$$ = (Node *) n;","CreateForeignTableStmt *n = makeNode(CreateForeignTableStmt);\n\n\t\t\t\t\t$7->relpersistence = RELPERSISTENCE_PERMANENT;\n\t\t\t\t\tn->base.relation = $7;\n\t\t\t\t\tn->base.inhRelations = list_make1($10);\n\t\t\t\t\tn->base.tableElts = $11;\n\t\t\t\t\tn->base.partbound = $12;\n\t\t\t\t\tn->base.ofTypename = NULL;\n\t\t\t\t\tn->base.constraints = NIL;\n\t\t\t\t\tn->base.options = NIL;\n\t\t\t\t\tn->base.oncommit = ONCOMMIT_NOOP;\n\t\t\t\t\tn->base.tablespacename = NULL;\n\t\t\t\t\tn->base.if_not_exists = true;\n\t\t\t\t\t/* FDW-specific data */\n\t\t\t\t\tn->servername = $14;\n\t\t\t\t\tn->options = $15;\n\t\t\t\t\t$$ = (Node *) n;","ImportForeignSchemaStmt *n = makeNode(ImportForeignSchemaStmt);\n\n\t\t\t\tn->server_name = $8;\n\t\t\t\tn->remote_schema = $4;\n\t\t\t\tn->local_schema = $10;\n\t\t\t\tn->list_type = $5->type;\n\t\t\t\tn->table_list = $5->table_names;\n\t\t\t\tn->options = $11;\n\t\t\t\t$$ = (Node *) n;","$$ = FDW_IMPORT_SCHEMA_LIMIT_TO;","$$ = FDW_IMPORT_SCHEMA_EXCEPT;","ImportQual *n = (ImportQual *) palloc(sizeof(ImportQual));\n\n\t\t\t\tn->type = $1;\n\t\t\t\tn->table_names = $3;\n\t\t\t\t$$ = n;","ImportQual *n = (ImportQual *) palloc(sizeof(ImportQual));\n\t\t\t\tn->type = FDW_IMPORT_SCHEMA_ALL;\n\t\t\t\tn->table_names = NIL;\n\t\t\t\t$$ = n;",
    "CreateUserMappingStmt *n = makeNode(CreateUserMappingStmt);\n\n\t\t\t\t\tn->user = $5;\n\t\t\t\t\tn->servername = $7;\n\t\t\t\t\tn->options = $8;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateUserMappingStmt *n = makeNode(CreateUserMappingStmt);\n\n\t\t\t\t\tn->user = $8;\n\t\t\t\t\tn->servername = $10;\n\t\t\t\t\tn->options = $11;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1;","$$ = makeRoleSpec(ROLESPEC_CURRENT_USER, @1);","DropUserMappingStmt *n = makeNode(DropUserMappingStmt);\n\n\t\t\t\t\tn->user = $5;\n\t\t\t\t\tn->servername = $7;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","DropUserMappingStmt *n = makeNode(DropUserMappingStmt);\n\n\t\t\t\t\tn->user = $7;\n\t\t\t\t\tn->servername = $9;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterUserMappingStmt *n = makeNode(AlterUserMappingStmt);\n\n\t\t\t\t\tn->user = $5;\n\t\t\t\t\tn->servername = $7;\n\t\t\t\t\tn->options = $8;\n\t\t\t\t\t$$ = (Node *) n;","CreatePolicyStmt *n = makeNode(CreatePolicyStmt);\n\n\t\t\t\t\tn->policy_name = $3;\n\t\t\t\t\tn->table = $5;\n\t\t\t\t\tn->permissive = $6;\n\t\t\t\t\tn->cmd_name = $7;\n\t\t\t\t\tn->roles = $8;\n\t\t\t\t\tn->qual = $9;\n\t\t\t\t\tn->with_check = $10;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterPolicyStmt *n = makeNode(AlterPolicyStmt);\n\n\t\t\t\t\tn->policy_name = $3;\n\t\t\t\t\tn->table = $5;\n\t\t\t\t\tn->roles = $6;\n\t\t\t\t\tn->qual = $7;\n\t\t\t\t\tn->with_check = $8;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $3;","$$ = NULL;","$$ = $4;","$$ = NULL;","$$ = $2;","$$ = list_make1(makeRoleSpec(ROLESPEC_PUBLIC, -1));","$$ = $2;",
    "$$ = NULL;","if (strcmp($2, \"permissive\") == 0)\n\t\t\t\t\t\t$$ = true;\n\t\t\t\t\telse if (strcmp($2, \"restrictive\") == 0)\n\t\t\t\t\t\t$$ = false;\n\t\t\t\t\telse\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"unrecognized row security option \\\"%s\\\"\", $2),\n\t\t\t\t\t\t\t\t errhint(\"Only PERMISSIVE or RESTRICTIVE policies are supported currently.\"),\n\t\t\t\t\t\t\t\t parser_errposition(@2)));","$$ = true;","$$ = $2;","$$ = \"all\";","$$ = \"all\";","$$ = \"select\";","$$ = \"insert\";",
    "$$ = \"update\";","$$ = \"delete\";","CreateAmStmt *n = makeNode(CreateAmStmt);\n\n\t\t\t\t\tn->amname = $4;\n\t\t\t\t\tn->handler_name = $8;\n\t\t\t\t\tn->amtype = $6;\n\t\t\t\t\t$$ = (Node *) n;","$$ = AMTYPE_INDEX;","$$ = AMTYPE_TABLE;","CreateTrigStmt *n = makeNode(CreateTrigStmt);\n\n\t\t\t\t\tn->replace = $2;\n\t\t\t\t\tn->isconstraint = false;\n\t\t\t\t\tn->trigname = $4;\n\t\t\t\t\tn->relation = $8;\n\t\t\t\t\tn->funcname = $14;\n\t\t\t\t\tn->args = $16;\n\t\t\t\t\tn->row = $10;\n\t\t\t\t\tn->timing = $5;\n\t\t\t\t\tn->events = intVal(linitial($6));\n\t\t\t\t\tn->columns = (List *) lsecond($6);\n\t\t\t\t\tn->whenClause = $11;\n\t\t\t\t\tn->transitionRels = $9;\n\t\t\t\t\tn->deferrable = false;\n\t\t\t\t\tn->initdeferred = false;\n\t\t\t\t\tn->constrrel = NULL;\n\t\t\t\t\t$$ = (Node *) n;","CreateTrigStmt *n = makeNode(CreateTrigStmt);\n\n\t\t\t\t\tn->replace = $2;\n\t\t\t\t\tif (n->replace) /* not supported, see CreateTrigger */\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t\t errmsg(\"CREATE OR REPLACE CONSTRAINT TRIGGER is not supported\")));\n\t\t\t\t\tn->isconstraint = true;\n\t\t\t\t\tn->trigname = $5;\n\t\t\t\t\tn->relation = $9;\n\t\t\t\t\tn->funcname = $18;\n\t\t\t\t\tn->args = $20;\n\t\t\t\t\tn->row = true;\n\t\t\t\t\tn->timing = TRIGGER_TYPE_AFTER;\n\t\t\t\t\tn->events = intVal(linitial($7));\n\t\t\t\t\tn->columns = (List *) lsecond($7);\n\t\t\t\t\tn->whenClause = $15;\n\t\t\t\t\tn->transitionRels = NIL;\n\t\t\t\t\tprocessCASbits($11, @11, \"TRIGGER\",\n\t\t\t\t\t\t\t\t   &n->deferrable, &n->initdeferred, NULL,\n\t\t\t\t\t\t\t\t   NULL, yyscanner);\n\t\t\t\t\tn->constrrel = $10;\n\t\t\t\t\t$$ = (Node *) n;","$$ = TRIGGER_TYPE_BEFORE;",
    "$$ = TRIGGER_TYPE_AFTER;","$$ = TRIGGER_TYPE_INSTEAD;","$$ = $1;","int\t\t\tevents1 = intVal(linitial($1));\n\t\t\t\t\tint\t\t\tevents2 = intVal(linitial($3));\n\t\t\t\t\tList\t   *columns1 = (List *) lsecond($1);\n\t\t\t\t\tList\t   *columns2 = (List *) lsecond($3);\n\n\t\t\t\t\tif (events1 & events2)\n\t\t\t\t\t\tparser_yyerror(\"duplicate trigger events specified\");\n\t\t\t\t\t/*\n\t\t\t\t\t * concat'ing the columns lists loses information about\n\t\t\t\t\t * which columns went with which event, but so long as\n\t\t\t\t\t * only UPDATE carries columns and we disallow multiple\n\t\t\t\t\t * UPDATE items, it doesn't matter.  Command execution\n\t\t\t\t\t * should just ignore the columns for non-UPDATE events.\n\t\t\t\t\t */\n\t\t\t\t\t$$ = list_make2(makeInteger(events1 | events2),\n\t\t\t\t\t\t\t\t\tlist_concat(columns1, columns2));","$$ = list_make2(makeInteger(TRIGGER_TYPE_INSERT), NIL);","$$ = list_make2(makeInteger(TRIGGER_TYPE_DELETE), NIL);","$$ = list_make2(makeInteger(TRIGGER_TYPE_UPDATE), NIL);","$$ = list_make2(makeInteger(TRIGGER_TYPE_UPDATE), $3);",
    "$$ = list_make2(makeInteger(TRIGGER_TYPE_TRUNCATE), NIL);","$$ = $2;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $2);","TriggerTransition *n = makeNode(TriggerTransition);\n\n\t\t\t\t\tn->name = $4;\n\t\t\t\t\tn->isNew = $1;\n\t\t\t\t\tn->isTable = $2;\n\t\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;",
    "$$ = true;","$$ = false;","$$ = $1;","$$ = $3;","/*\n\t\t\t\t\t * If ROW/STATEMENT not specified, default to\n\t\t\t\t\t * STATEMENT, per SQL\n\t\t\t\t\t */\n\t\t\t\t\t$$ = false;","","","$$ = true;",
    "$$ = false;","$$ = $3;","$$ = NULL;","","","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = NIL;",
    "$$ = (Node *) makeString(psprintf(\"%d\", $1));","$$ = (Node *) makeString($1);","$$ = (Node *) makeString($1);","$$ = (Node *) makeString($1);","$$ = $2;","$$ = NULL;","$$ = 0;","/*\n\t\t\t\t\t * We must complain about conflicting options.\n\t\t\t\t\t * We could, but choose not to, complain about redundant\n\t\t\t\t\t * options (ie, where $2's bit is already set in $1).\n\t\t\t\t\t */\n\t\t\t\t\tint\t\tnewspec = $1 | $2;\n\n\t\t\t\t\t/* special message for this case */\n\t\t\t\t\tif ((newspec & (CAS_NOT_DEFERRABLE | CAS_INITIALLY_DEFERRED)) == (CAS_NOT_DEFERRABLE | CAS_INITIALLY_DEFERRED))\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"constraint declared INITIALLY DEFERRED must be DEFERRABLE\"),\n\t\t\t\t\t\t\t\t parser_errposition(@2)));\n\t\t\t\t\t/* generic message for other conflicts */\n\t\t\t\t\tif ((newspec & (CAS_NOT_DEFERRABLE | CAS_DEFERRABLE)) == (CAS_NOT_DEFERRABLE | CAS_DEFERRABLE) ||\n\t\t\t\t\t\t(newspec & (CAS_INITIALLY_IMMEDIATE | CAS_INITIALLY_DEFERRED)) == (CAS_INITIALLY_IMMEDIATE | CAS_INITIALLY_DEFERRED))\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"conflicting constraint properties\"),\n\t\t\t\t\t\t\t\t parser_errposition(@2)));\n\t\t\t\t\t$$ = newspec;",
    "$$ = CAS_NOT_DEFERRABLE;","$$ = CAS_DEFERRABLE;","$$ = CAS_INITIALLY_IMMEDIATE;","$$ = CAS_INITIALLY_DEFERRED;","$$ = CAS_NOT_VALID;","$$ = CAS_NO_INHERIT;","CreateEventTrigStmt *n = makeNode(CreateEventTrigStmt);\n\n\t\t\t\t\tn->trigname = $4;\n\t\t\t\t\tn->eventname = $6;\n\t\t\t\t\tn->whenclause = NULL;\n\t\t\t\t\tn->funcname = $9;\n\t\t\t\t\t$$ = (Node *) n;","CreateEventTrigStmt *n = makeNode(CreateEventTrigStmt);\n\n\t\t\t\t\tn->trigname = $4;\n\t\t\t\t\tn->eventname = $6;\n\t\t\t\t\tn->whenclause = $8;\n\t\t\t\t\tn->funcname = $11;\n\t\t\t\t\t$$ = (Node *) n;",
    "$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeDefElem($1, (Node *) $4, @1);","$$ = list_make1(makeString($1));","$$ = lappend($1, makeString($3));","AlterEventTrigStmt *n = makeNode(AlterEventTrigStmt);\n\n\t\t\t\t\tn->trigname = $4;\n\t\t\t\t\tn->tgenabled = $5;\n\t\t\t\t\t$$ = (Node *) n;","$$ = TRIGGER_FIRES_ON_ORIGIN;","$$ = TRIGGER_FIRES_ON_REPLICA;",
    "$$ = TRIGGER_FIRES_ALWAYS;","$$ = TRIGGER_DISABLED;","ereport(ERROR,\n\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t errmsg(\"CREATE ASSERTION is not yet implemented\")));\n\n\t\t\t\t\t$$ = NULL;","DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_AGGREGATE;\n\t\t\t\t\tn->oldstyle = false;\n\t\t\t\t\tn->replace = $2;\n\t\t\t\t\tn->defnames = $4;\n\t\t\t\t\tn->args = $5;\n\t\t\t\t\tn->definition = $6;\n\t\t\t\t\t$$ = (Node *) n;","/* old-style (pre-8.2) syntax for CREATE AGGREGATE */\n\t\t\t\t\tDefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_AGGREGATE;\n\t\t\t\t\tn->oldstyle = true;\n\t\t\t\t\tn->replace = $2;\n\t\t\t\t\tn->defnames = $4;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->definition = $5;\n\t\t\t\t\t$$ = (Node *) n;","DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_OPERATOR;\n\t\t\t\t\tn->oldstyle = false;\n\t\t\t\t\tn->defnames = $3;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->definition = $4;\n\t\t\t\t\t$$ = (Node *) n;","DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_TYPE;\n\t\t\t\t\tn->oldstyle = false;\n\t\t\t\t\tn->defnames = $3;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->definition = $4;\n\t\t\t\t\t$$ = (Node *) n;","/* Shell type (identified by lack of definition) */\n\t\t\t\t\tDefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_TYPE;\n\t\t\t\t\tn->oldstyle = false;\n\t\t\t\t\tn->defnames = $3;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->definition = NIL;\n\t\t\t\t\t$$ = (Node *) n;",
    "CompositeTypeStmt *n = makeNode(CompositeTypeStmt);\n\n\t\t\t\t\t/* can't use qualified_name, sigh */\n\t\t\t\t\tn->typevar = makeRangeVarFromAnyName($3, @3, yyscanner);\n\t\t\t\t\tn->coldeflist = $6;\n\t\t\t\t\t$$ = (Node *) n;","CreateEnumStmt *n = makeNode(CreateEnumStmt);\n\n\t\t\t\t\tn->typeName = $3;\n\t\t\t\t\tn->vals = $7;\n\t\t\t\t\t$$ = (Node *) n;","CreateRangeStmt *n = makeNode(CreateRangeStmt);\n\n\t\t\t\t\tn->typeName = $3;\n\t\t\t\t\tn->params = $6;\n\t\t\t\t\t$$ = (Node *) n;","DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_TSPARSER;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->defnames = $5;\n\t\t\t\t\tn->definition = $6;\n\t\t\t\t\t$$ = (Node *) n;","DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_TSDICTIONARY;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->defnames = $5;\n\t\t\t\t\tn->definition = $6;\n\t\t\t\t\t$$ = (Node *) n;","DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_TSTEMPLATE;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->defnames = $5;\n\t\t\t\t\tn->definition = $6;\n\t\t\t\t\t$$ = (Node *) n;","DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_TSCONFIGURATION;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->defnames = $5;\n\t\t\t\t\tn->definition = $6;\n\t\t\t\t\t$$ = (Node *) n;","DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_COLLATION;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->defnames = $3;\n\t\t\t\t\tn->definition = $4;\n\t\t\t\t\t$$ = (Node *) n;",
    "DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_COLLATION;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->defnames = $6;\n\t\t\t\t\tn->definition = $7;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;","DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_COLLATION;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->defnames = $3;\n\t\t\t\t\tn->definition = list_make1(makeDefElem(\"from\", (Node *) $5, @5));\n\t\t\t\t\t$$ = (Node *) n;","DefineStmt *n = makeNode(DefineStmt);\n\n\t\t\t\t\tn->kind = OBJECT_COLLATION;\n\t\t\t\t\tn->args = NIL;\n\t\t\t\t\tn->defnames = $6;\n\t\t\t\t\tn->definition = list_make1(makeDefElem(\"from\", (Node *) $8, @8));\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeDefElem($1, (Node *) $3, @1);","$$ = makeDefElem($1, NULL, @1);",
    "$$ = (Node *) $1;","$$ = (Node *) makeString(pstrdup($1));","$$ = (Node *) $1;","$$ = (Node *) $1;","$$ = (Node *) makeString($1);","$$ = (Node *) makeString(pstrdup($1));","$$ = $2;","$$ = list_make1($1);",
    "$$ = lappend($1, $3);","$$ = makeDefElem($1, (Node *) $3, @1);","$$ = $1;","$$ = NIL;","$$ = list_make1(makeString($1));","$$ = lappend($1, makeString($3));","AlterEnumStmt *n = makeNode(AlterEnumStmt);\n\n\t\t\t\tn->typeName = $3;\n\t\t\t\tn->oldVal = NULL;\n\t\t\t\tn->newVal = $7;\n\t\t\t\tn->newValNeighbor = NULL;\n\t\t\t\tn->newValIsAfter = true;\n\t\t\t\tn->skipIfNewValExists = $6;\n\t\t\t\t$$ = (Node *) n;","AlterEnumStmt *n = makeNode(AlterEnumStmt);\n\n\t\t\t\tn->typeName = $3;\n\t\t\t\tn->oldVal = NULL;\n\t\t\t\tn->newVal = $7;\n\t\t\t\tn->newValNeighbor = $9;\n\t\t\t\tn->newValIsAfter = false;\n\t\t\t\tn->skipIfNewValExists = $6;\n\t\t\t\t$$ = (Node *) n;",
    "AlterEnumStmt *n = makeNode(AlterEnumStmt);\n\n\t\t\t\tn->typeName = $3;\n\t\t\t\tn->oldVal = NULL;\n\t\t\t\tn->newVal = $7;\n\t\t\t\tn->newValNeighbor = $9;\n\t\t\t\tn->newValIsAfter = true;\n\t\t\t\tn->skipIfNewValExists = $6;\n\t\t\t\t$$ = (Node *) n;","AlterEnumStmt *n = makeNode(AlterEnumStmt);\n\n\t\t\t\tn->typeName = $3;\n\t\t\t\tn->oldVal = $6;\n\t\t\t\tn->newVal = $8;\n\t\t\t\tn->newValNeighbor = NULL;\n\t\t\t\tn->newValIsAfter = false;\n\t\t\t\tn->skipIfNewValExists = false;\n\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;","CreateOpClassStmt *n = makeNode(CreateOpClassStmt);\n\n\t\t\t\t\tn->opclassname = $4;\n\t\t\t\t\tn->isDefault = $5;\n\t\t\t\t\tn->datatype = $8;\n\t\t\t\t\tn->amname = $10;\n\t\t\t\t\tn->opfamilyname = $11;\n\t\t\t\t\tn->items = $13;\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make1($1);","$$ = lappend($1, $3);","CreateOpClassItem *n = makeNode(CreateOpClassItem);\n\t\t\t\t\tObjectWithArgs *owa = makeNode(ObjectWithArgs);\n\n\t\t\t\t\towa->objname = $3;\n\t\t\t\t\towa->objargs = NIL;\n\t\t\t\t\tn->itemtype = OPCLASS_ITEM_OPERATOR;\n\t\t\t\t\tn->name = owa;\n\t\t\t\t\tn->number = $2;\n\t\t\t\t\tn->order_family = $4;\n\t\t\t\t\t$$ = (Node *) n;",
    "CreateOpClassItem *n = makeNode(CreateOpClassItem);\n\n\t\t\t\t\tn->itemtype = OPCLASS_ITEM_OPERATOR;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->number = $2;\n\t\t\t\t\tn->order_family = $4;\n\t\t\t\t\t$$ = (Node *) n;","CreateOpClassItem *n = makeNode(CreateOpClassItem);\n\n\t\t\t\t\tn->itemtype = OPCLASS_ITEM_FUNCTION;\n\t\t\t\t\tn->name = $3;\n\t\t\t\t\tn->number = $2;\n\t\t\t\t\t$$ = (Node *) n;","CreateOpClassItem *n = makeNode(CreateOpClassItem);\n\n\t\t\t\t\tn->itemtype = OPCLASS_ITEM_FUNCTION;\n\t\t\t\t\tn->name = $6;\n\t\t\t\t\tn->number = $2;\n\t\t\t\t\tn->class_args = $4;\n\t\t\t\t\t$$ = (Node *) n;","CreateOpClassItem *n = makeNode(CreateOpClassItem);\n\n\t\t\t\t\tn->itemtype = OPCLASS_ITEM_STORAGETYPE;\n\t\t\t\t\tn->storedtype = $2;\n\t\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;","$$ = $2;","$$ = NIL;",
    "$$ = NIL;","$$ = $4;","$$ = NIL;","/*\n\t\t\t\t\t * RECHECK no longer does anything in opclass definitions,\n\t\t\t\t\t * but we still accept it to ease porting of old database\n\t\t\t\t\t * dumps.\n\t\t\t\t\t */\n\t\t\t\t\tereport(NOTICE,\n\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t errmsg(\"RECHECK is no longer required\"),\n\t\t\t\t\t\t\t errhint(\"Update your data type.\"),\n\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t$$ = true;","$$ = false;","CreateOpFamilyStmt *n = makeNode(CreateOpFamilyStmt);\n\n\t\t\t\t\tn->opfamilyname = $4;\n\t\t\t\t\tn->amname = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOpFamilyStmt *n = makeNode(AlterOpFamilyStmt);\n\n\t\t\t\t\tn->opfamilyname = $4;\n\t\t\t\t\tn->amname = $6;\n\t\t\t\t\tn->isDrop = false;\n\t\t\t\t\tn->items = $8;\n\t\t\t\t\t$$ = (Node *) n;","AlterOpFamilyStmt *n = makeNode(AlterOpFamilyStmt);\n\n\t\t\t\t\tn->opfamilyname = $4;\n\t\t\t\t\tn->amname = $6;\n\t\t\t\t\tn->isDrop = true;\n\t\t\t\t\tn->items = $8;\n\t\t\t\t\t$$ = (Node *) n;",
    "$$ = list_make1($1);","$$ = lappend($1, $3);","CreateOpClassItem *n = makeNode(CreateOpClassItem);\n\n\t\t\t\t\tn->itemtype = OPCLASS_ITEM_OPERATOR;\n\t\t\t\t\tn->number = $2;\n\t\t\t\t\tn->class_args = $4;\n\t\t\t\t\t$$ = (Node *) n;","CreateOpClassItem *n = makeNode(CreateOpClassItem);\n\n\t\t\t\t\tn->itemtype = OPCLASS_ITEM_FUNCTION;\n\t\t\t\t\tn->number = $2;\n\t\t\t\t\tn->class_args = $4;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->objects = list_make1(lcons(makeString($6), $4));\n\t\t\t\t\tn->removeType = OBJECT_OPCLASS;\n\t\t\t\t\tn->behavior = $7;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->objects = list_make1(lcons(makeString($8), $6));\n\t\t\t\t\tn->removeType = OBJECT_OPCLASS;\n\t\t\t\t\tn->behavior = $9;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->objects = list_make1(lcons(makeString($6), $4));\n\t\t\t\t\tn->removeType = OBJECT_OPFAMILY;\n\t\t\t\t\tn->behavior = $7;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->objects = list_make1(lcons(makeString($8), $6));\n\t\t\t\t\tn->removeType = OBJECT_OPFAMILY;\n\t\t\t\t\tn->behavior = $9;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "DropOwnedStmt *n = makeNode(DropOwnedStmt);\n\n\t\t\t\t\tn->roles = $4;\n\t\t\t\t\tn->behavior = $5;\n\t\t\t\t\t$$ = (Node *) n;","ReassignOwnedStmt *n = makeNode(ReassignOwnedStmt);\n\n\t\t\t\t\tn->roles = $4;\n\t\t\t\t\tn->newrole = $6;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = $2;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->objects = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = $2;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->objects = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = $2;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->objects = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = $2;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->objects = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = $2;\n\t\t\t\t\tn->objects = list_make1(lappend($5, makeString($3)));\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = $2;\n\t\t\t\t\tn->objects = list_make1(lappend($7, makeString($5)));\n\t\t\t\t\tn->behavior = $8;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_TYPE;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->objects = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_TYPE;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->objects = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_DOMAIN;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->objects = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_DOMAIN;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->objects = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_INDEX;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->objects = $4;\n\t\t\t\t\tn->behavior = $5;\n\t\t\t\t\tn->concurrent = true;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_INDEX;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->objects = $6;\n\t\t\t\t\tn->behavior = $7;\n\t\t\t\t\tn->concurrent = true;\n\t\t\t\t\t$$ = (Node *) n;","$$ = OBJECT_TABLE;","$$ = OBJECT_SEQUENCE;",
    "$$ = OBJECT_VIEW;","$$ = OBJECT_MATVIEW;","$$ = OBJECT_INDEX;","$$ = OBJECT_FOREIGN_TABLE;","$$ = OBJECT_COLLATION;","$$ = OBJECT_CONVERSION;","$$ = OBJECT_STATISTIC_EXT;","$$ = OBJECT_TSPARSER;",
    "$$ = OBJECT_TSDICTIONARY;","$$ = OBJECT_TSTEMPLATE;","$$ = OBJECT_TSCONFIGURATION;","$$ = $1;","$$ = OBJECT_DATABASE;","$$ = OBJECT_ROLE;","$$ = OBJECT_SUBSCRIPTION;","$$ = OBJECT_TABLESPACE;",
    "$$ = OBJECT_ACCESS_METHOD;","$$ = OBJECT_EVENT_TRIGGER;","$$ = OBJECT_EXTENSION;","$$ = OBJECT_FDW;","$$ = OBJECT_LANGUAGE;","$$ = OBJECT_PUBLICATION;","$$ = OBJECT_SCHEMA;","$$ = OBJECT_FOREIGN_SERVER;",
    "$$ = OBJECT_POLICY;","$$ = OBJECT_RULE;","$$ = OBJECT_TRIGGER;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = list_make1(makeString($1));","$$ = lcons(makeString($1), $2);","$$ = list_make1(makeString($2));",
    "$$ = lappend($1, makeString($3));","$$ = list_make1($1);","$$ = lappend($1, $3);","TruncateStmt *n = makeNode(TruncateStmt);\n\n\t\t\t\t\tn->relations = $3;\n\t\t\t\t\tn->restart_seqs = $4;\n\t\t\t\t\tn->behavior = $5;\n\t\t\t\t\t$$ = (Node *) n;","$$ = false;","$$ = true;","$$ = false;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = $3;\n\t\t\t\t\tn->object = (Node *) $4;\n\t\t\t\t\tn->comment = $6;\n\t\t\t\t\t$$ = (Node *) n;",
    "CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_COLUMN;\n\t\t\t\t\tn->object = (Node *) $4;\n\t\t\t\t\tn->comment = $6;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = $3;\n\t\t\t\t\tn->object = (Node *) makeString($4);\n\t\t\t\t\tn->comment = $6;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_TYPE;\n\t\t\t\t\tn->object = (Node *) $4;\n\t\t\t\t\tn->comment = $6;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_DOMAIN;\n\t\t\t\t\tn->object = (Node *) $4;\n\t\t\t\t\tn->comment = $6;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_AGGREGATE;\n\t\t\t\t\tn->object = (Node *) $4;\n\t\t\t\t\tn->comment = $6;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_FUNCTION;\n\t\t\t\t\tn->object = (Node *) $4;\n\t\t\t\t\tn->comment = $6;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_OPERATOR;\n\t\t\t\t\tn->object = (Node *) $4;\n\t\t\t\t\tn->comment = $6;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_TABCONSTRAINT;\n\t\t\t\t\tn->object = (Node *) lappend($6, makeString($4));\n\t\t\t\t\tn->comment = $8;\n\t\t\t\t\t$$ = (Node *) n;",
    "CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_DOMCONSTRAINT;\n\t\t\t\t\t/*\n\t\t\t\t\t * should use Typename not any_name in the production, but\n\t\t\t\t\t * there's a shift/reduce conflict if we do that, so fix it\n\t\t\t\t\t * up here.\n\t\t\t\t\t */\n\t\t\t\t\tn->object = (Node *) list_make2(makeTypeNameFromNameList($7), makeString($4));\n\t\t\t\t\tn->comment = $9;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = $3;\n\t\t\t\t\tn->object = (Node *) lappend($6, makeString($4));\n\t\t\t\t\tn->comment = $8;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_PROCEDURE;\n\t\t\t\t\tn->object = (Node *) $4;\n\t\t\t\t\tn->comment = $6;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_ROUTINE;\n\t\t\t\t\tn->object = (Node *) $4;\n\t\t\t\t\tn->comment = $6;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_TRANSFORM;\n\t\t\t\t\tn->object = (Node *) list_make2($5, makeString($7));\n\t\t\t\t\tn->comment = $9;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_OPCLASS;\n\t\t\t\t\tn->object = (Node *) lcons(makeString($7), $5);\n\t\t\t\t\tn->comment = $9;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_OPFAMILY;\n\t\t\t\t\tn->object = (Node *) lcons(makeString($7), $5);\n\t\t\t\t\tn->comment = $9;\n\t\t\t\t\t$$ = (Node *) n;","CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_LARGEOBJECT;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->comment = $7;\n\t\t\t\t\t$$ = (Node *) n;",
    "CommentStmt *n = makeNode(CommentStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_CAST;\n\t\t\t\t\tn->object = (Node *) list_make2($5, $7);\n\t\t\t\t\tn->comment = $10;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1;","$$ = NULL;","SecLabelStmt *n = makeNode(SecLabelStmt);\n\n\t\t\t\t\tn->provider = $3;\n\t\t\t\t\tn->objtype = $5;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\tn->label = $8;\n\t\t\t\t\t$$ = (Node *) n;","SecLabelStmt *n = makeNode(SecLabelStmt);\n\n\t\t\t\t\tn->provider = $3;\n\t\t\t\t\tn->objtype = OBJECT_COLUMN;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\tn->label = $8;\n\t\t\t\t\t$$ = (Node *) n;","SecLabelStmt *n = makeNode(SecLabelStmt);\n\n\t\t\t\t\tn->provider = $3;\n\t\t\t\t\tn->objtype = $5;\n\t\t\t\t\tn->object = (Node *) makeString($6);\n\t\t\t\t\tn->label = $8;\n\t\t\t\t\t$$ = (Node *) n;","SecLabelStmt *n = makeNode(SecLabelStmt);\n\n\t\t\t\t\tn->provider = $3;\n\t\t\t\t\tn->objtype = OBJECT_TYPE;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\tn->label = $8;\n\t\t\t\t\t$$ = (Node *) n;","SecLabelStmt *n = makeNode(SecLabelStmt);\n\n\t\t\t\t\tn->provider = $3;\n\t\t\t\t\tn->objtype = OBJECT_DOMAIN;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\tn->label = $8;\n\t\t\t\t\t$$ = (Node *) n;",
    "SecLabelStmt *n = makeNode(SecLabelStmt);\n\n\t\t\t\t\tn->provider = $3;\n\t\t\t\t\tn->objtype = OBJECT_AGGREGATE;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\tn->label = $8;\n\t\t\t\t\t$$ = (Node *) n;","SecLabelStmt *n = makeNode(SecLabelStmt);\n\n\t\t\t\t\tn->provider = $3;\n\t\t\t\t\tn->objtype = OBJECT_FUNCTION;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\tn->label = $8;\n\t\t\t\t\t$$ = (Node *) n;","SecLabelStmt *n = makeNode(SecLabelStmt);\n\n\t\t\t\t\tn->provider = $3;\n\t\t\t\t\tn->objtype = OBJECT_LARGEOBJECT;\n\t\t\t\t\tn->object = (Node *) $7;\n\t\t\t\t\tn->label = $9;\n\t\t\t\t\t$$ = (Node *) n;","SecLabelStmt *n = makeNode(SecLabelStmt);\n\n\t\t\t\t\tn->provider = $3;\n\t\t\t\t\tn->objtype = OBJECT_PROCEDURE;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\tn->label = $8;\n\t\t\t\t\t$$ = (Node *) n;","SecLabelStmt *n = makeNode(SecLabelStmt);\n\n\t\t\t\t\tn->provider = $3;\n\t\t\t\t\tn->objtype = OBJECT_ROUTINE;\n\t\t\t\t\tn->object = (Node *) $6;\n\t\t\t\t\tn->label = $8;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = NULL;","$$ = $1;",
    "$$ = NULL;","FetchStmt *n = (FetchStmt *) $2;\n\n\t\t\t\t\tn->ismove = false;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = (FetchStmt *) $2;\n\n\t\t\t\t\tn->ismove = true;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $1;\n\t\t\t\t\tn->direction = FETCH_FORWARD;\n\t\t\t\t\tn->howMany = 1;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $2;\n\t\t\t\t\tn->direction = FETCH_FORWARD;\n\t\t\t\t\tn->howMany = 1;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $3;\n\t\t\t\t\tn->direction = FETCH_FORWARD;\n\t\t\t\t\tn->howMany = 1;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $3;\n\t\t\t\t\tn->direction = FETCH_BACKWARD;\n\t\t\t\t\tn->howMany = 1;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $3;\n\t\t\t\t\tn->direction = FETCH_ABSOLUTE;\n\t\t\t\t\tn->howMany = 1;\n\t\t\t\t\t$$ = (Node *) n;",
    "FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $3;\n\t\t\t\t\tn->direction = FETCH_ABSOLUTE;\n\t\t\t\t\tn->howMany = -1;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $4;\n\t\t\t\t\tn->direction = FETCH_ABSOLUTE;\n\t\t\t\t\tn->howMany = $2;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $4;\n\t\t\t\t\tn->direction = FETCH_RELATIVE;\n\t\t\t\t\tn->howMany = $2;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $3;\n\t\t\t\t\tn->direction = FETCH_FORWARD;\n\t\t\t\t\tn->howMany = $1;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $3;\n\t\t\t\t\tn->direction = FETCH_FORWARD;\n\t\t\t\t\tn->howMany = FETCH_ALL;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $3;\n\t\t\t\t\tn->direction = FETCH_FORWARD;\n\t\t\t\t\tn->howMany = 1;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $4;\n\t\t\t\t\tn->direction = FETCH_FORWARD;\n\t\t\t\t\tn->howMany = $2;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $4;\n\t\t\t\t\tn->direction = FETCH_FORWARD;\n\t\t\t\t\tn->howMany = FETCH_ALL;\n\t\t\t\t\t$$ = (Node *) n;",
    "FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $3;\n\t\t\t\t\tn->direction = FETCH_BACKWARD;\n\t\t\t\t\tn->howMany = 1;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $4;\n\t\t\t\t\tn->direction = FETCH_BACKWARD;\n\t\t\t\t\tn->howMany = $2;\n\t\t\t\t\t$$ = (Node *) n;","FetchStmt *n = makeNode(FetchStmt);\n\n\t\t\t\t\tn->portalname = $4;\n\t\t\t\t\tn->direction = FETCH_BACKWARD;\n\t\t\t\t\tn->howMany = FETCH_ALL;\n\t\t\t\t\t$$ = (Node *) n;","","","","","GrantStmt *n = makeNode(GrantStmt);\n\n\t\t\t\t\tn->is_grant = true;\n\t\t\t\t\tn->privileges = $2;\n\t\t\t\t\tn->targtype = ($4)->targtype;\n\t\t\t\t\tn->objtype = ($4)->objtype;\n\t\t\t\t\tn->objects = ($4)->objs;\n\t\t\t\t\tn->grantees = $6;\n\t\t\t\t\tn->grant_option = $7;\n\t\t\t\t\tn->grantor = $8;\n\t\t\t\t\t$$ = (Node *) n;",
    "GrantStmt *n = makeNode(GrantStmt);\n\n\t\t\t\t\tn->is_grant = false;\n\t\t\t\t\tn->grant_option = false;\n\t\t\t\t\tn->privileges = $2;\n\t\t\t\t\tn->targtype = ($4)->targtype;\n\t\t\t\t\tn->objtype = ($4)->objtype;\n\t\t\t\t\tn->objects = ($4)->objs;\n\t\t\t\t\tn->grantees = $6;\n\t\t\t\t\tn->grantor = $7;\n\t\t\t\t\tn->behavior = $8;\n\t\t\t\t\t$$ = (Node *) n;","GrantStmt *n = makeNode(GrantStmt);\n\n\t\t\t\t\tn->is_grant = false;\n\t\t\t\t\tn->grant_option = true;\n\t\t\t\t\tn->privileges = $5;\n\t\t\t\t\tn->targtype = ($7)->targtype;\n\t\t\t\t\tn->objtype = ($7)->objtype;\n\t\t\t\t\tn->objects = ($7)->objs;\n\t\t\t\t\tn->grantees = $9;\n\t\t\t\t\tn->grantor = $10;\n\t\t\t\t\tn->behavior = $11;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1;","$$ = NIL;","$$ = NIL;","AccessPriv *n = makeNode(AccessPriv);\n\n\t\t\t\t\tn->priv_name = NULL;\n\t\t\t\t\tn->cols = $3;\n\t\t\t\t\t$$ = list_make1(n);","AccessPriv *n = makeNode(AccessPriv);\n\n\t\t\t\t\tn->priv_name = NULL;\n\t\t\t\t\tn->cols = $4;\n\t\t\t\t\t$$ = list_make1(n);","$$ = list_make1($1);",
    "$$ = lappend($1, $3);","AccessPriv *n = makeNode(AccessPriv);\n\n\t\t\t\tn->priv_name = pstrdup($1);\n\t\t\t\tn->cols = $2;\n\t\t\t\t$$ = n;","AccessPriv *n = makeNode(AccessPriv);\n\n\t\t\t\tn->priv_name = pstrdup($1);\n\t\t\t\tn->cols = $2;\n\t\t\t\t$$ = n;","AccessPriv *n = makeNode(AccessPriv);\n\n\t\t\t\tn->priv_name = pstrdup($1);\n\t\t\t\tn->cols = $2;\n\t\t\t\t$$ = n;","AccessPriv *n = makeNode(AccessPriv);\n\t\t\t\tn->priv_name = pstrdup(\"alter system\");\n\t\t\t\tn->cols = NIL;\n\t\t\t\t$$ = n;","AccessPriv *n = makeNode(AccessPriv);\n\n\t\t\t\tn->priv_name = $1;\n\t\t\t\tn->cols = $2;\n\t\t\t\t$$ = n;","$$ = list_make1(makeString($1));","$$ = lappend($1, makeString($3));",
    "$$ = $1;","$$ = psprintf(\"%s.%s\", $1, $3);","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_TABLE;\n\t\t\t\t\tn->objs = $1;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_TABLE;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_SEQUENCE;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_FDW;\n\t\t\t\t\tn->objs = $4;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_FOREIGN_SERVER;\n\t\t\t\t\tn->objs = $3;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_FUNCTION;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;",
    "PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_PROCEDURE;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_ROUTINE;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_DATABASE;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_DOMAIN;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_LANGUAGE;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_LARGEOBJECT;\n\t\t\t\t\tn->objs = $3;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_PARAMETER_ACL;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_SCHEMA;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;",
    "PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_TABLESPACE;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_OBJECT;\n\t\t\t\t\tn->objtype = OBJECT_TYPE;\n\t\t\t\t\tn->objs = $2;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_ALL_IN_SCHEMA;\n\t\t\t\t\tn->objtype = OBJECT_TABLE;\n\t\t\t\t\tn->objs = $5;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_ALL_IN_SCHEMA;\n\t\t\t\t\tn->objtype = OBJECT_SEQUENCE;\n\t\t\t\t\tn->objs = $5;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_ALL_IN_SCHEMA;\n\t\t\t\t\tn->objtype = OBJECT_FUNCTION;\n\t\t\t\t\tn->objs = $5;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_ALL_IN_SCHEMA;\n\t\t\t\t\tn->objtype = OBJECT_PROCEDURE;\n\t\t\t\t\tn->objs = $5;\n\t\t\t\t\t$$ = n;","PrivTarget *n = (PrivTarget *) palloc(sizeof(PrivTarget));\n\n\t\t\t\t\tn->targtype = ACL_TARGET_ALL_IN_SCHEMA;\n\t\t\t\t\tn->objtype = OBJECT_ROUTINE;\n\t\t\t\t\tn->objs = $5;\n\t\t\t\t\t$$ = n;","$$ = list_make1($1);",
    "$$ = lappend($1, $3);","$$ = $1;","$$ = $2;","$$ = true;","$$ = false;","GrantRoleStmt *n = makeNode(GrantRoleStmt);\n\n\t\t\t\t\tn->is_grant = true;\n\t\t\t\t\tn->granted_roles = $2;\n\t\t\t\t\tn->grantee_roles = $4;\n\t\t\t\t\tn->opt = NIL;\n\t\t\t\t\tn->grantor = $5;\n\t\t\t\t\t$$ = (Node *) n;","GrantRoleStmt *n = makeNode(GrantRoleStmt);\n\n\t\t\t\t\tn->is_grant = true;\n\t\t\t\t\tn->granted_roles = $2;\n\t\t\t\t\tn->grantee_roles = $4;\n\t\t\t\t\tn->opt = $6;\n\t\t\t\t\tn->grantor = $7;\n\t\t\t\t\t$$ = (Node *) n;","GrantRoleStmt *n = makeNode(GrantRoleStmt);\n\n\t\t\t\t\tn->is_grant = false;\n\t\t\t\t\tn->opt = NIL;\n\t\t\t\t\tn->granted_roles = $2;\n\t\t\t\t\tn->grantee_roles = $4;\n\t\t\t\t\tn->grantor = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\t$$ = (Node *) n;",
    "GrantRoleStmt *n = makeNode(GrantRoleStmt);\n\t\t\t\t\tDefElem *opt;\n\n\t\t\t\t\topt = makeDefElem(pstrdup($2),\n\t\t\t\t\t\t\t\t\t  (Node *) makeBoolean(false), @2);\n\t\t\t\t\tn->is_grant = false;\n\t\t\t\t\tn->opt = list_make1(opt);\n\t\t\t\t\tn->granted_roles = $5;\n\t\t\t\t\tn->grantee_roles = $7;\n\t\t\t\t\tn->grantor = $8;\n\t\t\t\t\tn->behavior = $9;\n\t\t\t\t\t$$ = (Node *) n;","$$ = lappend($1, $3);","$$ = list_make1($1);","$$ = makeDefElem(pstrdup($1), $2, @1);","$$ = (Node *) makeBoolean(true);","$$ = (Node *) makeBoolean(true);","$$ = (Node *) makeBoolean(false);","$$ = $3;",
    "$$ = NULL;","AlterDefaultPrivilegesStmt *n = makeNode(AlterDefaultPrivilegesStmt);\n\n\t\t\t\t\tn->options = $4;\n\t\t\t\t\tn->action = (GrantStmt *) $5;\n\t\t\t\t\t$$ = (Node *) n;","$$ = lappend($1, $2);","$$ = NIL;","$$ = makeDefElem(\"schemas\", (Node *) $3, @1);","$$ = makeDefElem(\"roles\", (Node *) $3, @1);","$$ = makeDefElem(\"roles\", (Node *) $3, @1);","GrantStmt *n = makeNode(GrantStmt);\n\n\t\t\t\t\tn->is_grant = true;\n\t\t\t\t\tn->privileges = $2;\n\t\t\t\t\tn->targtype = ACL_TARGET_DEFAULTS;\n\t\t\t\t\tn->objtype = $4;\n\t\t\t\t\tn->objects = NIL;\n\t\t\t\t\tn->grantees = $6;\n\t\t\t\t\tn->grant_option = $7;\n\t\t\t\t\t$$ = (Node *) n;",
    "GrantStmt *n = makeNode(GrantStmt);\n\n\t\t\t\t\tn->is_grant = false;\n\t\t\t\t\tn->grant_option = false;\n\t\t\t\t\tn->privileges = $2;\n\t\t\t\t\tn->targtype = ACL_TARGET_DEFAULTS;\n\t\t\t\t\tn->objtype = $4;\n\t\t\t\t\tn->objects = NIL;\n\t\t\t\t\tn->grantees = $6;\n\t\t\t\t\tn->behavior = $7;\n\t\t\t\t\t$$ = (Node *) n;","GrantStmt *n = makeNode(GrantStmt);\n\n\t\t\t\t\tn->is_grant = false;\n\t\t\t\t\tn->grant_option = true;\n\t\t\t\t\tn->privileges = $5;\n\t\t\t\t\tn->targtype = ACL_TARGET_DEFAULTS;\n\t\t\t\t\tn->objtype = $7;\n\t\t\t\t\tn->objects = NIL;\n\t\t\t\t\tn->grantees = $9;\n\t\t\t\t\tn->behavior = $10;\n\t\t\t\t\t$$ = (Node *) n;","$$ = OBJECT_TABLE;","$$ = OBJECT_FUNCTION;","$$ = OBJECT_FUNCTION;","$$ = OBJECT_SEQUENCE;","$$ = OBJECT_TYPE;","$$ = OBJECT_SCHEMA;",
    "IndexStmt *n = makeNode(IndexStmt);\n\n\t\t\t\t\tn->unique = $2;\n\t\t\t\t\tn->concurrent = $4;\n\t\t\t\t\tn->idxname = $5;\n\t\t\t\t\tn->relation = $7;\n\t\t\t\t\tn->accessMethod = $8;\n\t\t\t\t\tn->indexParams = $10;\n\t\t\t\t\tn->indexIncludingParams = $12;\n\t\t\t\t\tn->nulls_not_distinct = !$13;\n\t\t\t\t\tn->options = $14;\n\t\t\t\t\tn->tableSpace = $15;\n\t\t\t\t\tn->whereClause = $16;\n\t\t\t\t\tn->excludeOpNames = NIL;\n\t\t\t\t\tn->idxcomment = NULL;\n\t\t\t\t\tn->indexOid = InvalidOid;\n\t\t\t\t\tn->oldNumber = InvalidRelFileNumber;\n\t\t\t\t\tn->oldCreateSubid = InvalidSubTransactionId;\n\t\t\t\t\tn->oldFirstRelfilelocatorSubid = InvalidSubTransactionId;\n\t\t\t\t\tn->primary = false;\n\t\t\t\t\tn->isconstraint = false;\n\t\t\t\t\tn->deferrable = false;\n\t\t\t\t\tn->initdeferred = false;\n\t\t\t\t\tn->transformed = false;\n\t\t\t\t\tn->if_not_exists = false;\n\t\t\t\t\tn->reset_default_tblspc = false;\n\t\t\t\t\t$$ = (Node *) n;","IndexStmt *n = makeNode(IndexStmt);\n\n\t\t\t\t\tn->unique = $2;\n\t\t\t\t\tn->concurrent = $4;\n\t\t\t\t\tn->idxname = $8;\n\t\t\t\t\tn->relation = $10;\n\t\t\t\t\tn->accessMethod = $11;\n\t\t\t\t\tn->indexParams = $13;\n\t\t\t\t\tn->indexIncludingParams = $15;\n\t\t\t\t\tn->nulls_not_distinct = !$16;\n\t\t\t\t\tn->options = $17;\n\t\t\t\t\tn->tableSpace = $18;\n\t\t\t\t\tn->whereClause = $19;\n\t\t\t\t\tn->excludeOpNames = NIL;\n\t\t\t\t\tn->idxcomment = NULL;\n\t\t\t\t\tn->indexOid = InvalidOid;\n\t\t\t\t\tn->oldNumber = InvalidRelFileNumber;\n\t\t\t\t\tn->oldCreateSubid = InvalidSubTransactionId;\n\t\t\t\t\tn->oldFirstRelfilelocatorSubid = InvalidSubTransactionId;\n\t\t\t\t\tn->primary = false;\n\t\t\t\t\tn->isconstraint = false;\n\t\t\t\t\tn->deferrable = false;\n\t\t\t\t\tn->initdeferred = false;\n\t\t\t\t\tn->transformed = false;\n\t\t\t\t\tn->if_not_exists = true;\n\t\t\t\t\tn->reset_default_tblspc = false;\n\t\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;","$$ = $2;","$$ = DEFAULT_INDEX_TYPE;","$$ = list_make1($1);","$$ = lappend($1, $3);",
    "$$ = makeNode(IndexElem);\n\t\t\t$$->name = NULL;\n\t\t\t$$->expr = NULL;\n\t\t\t$$->indexcolname = NULL;\n\t\t\t$$->collation = $1;\n\t\t\t$$->opclass = $2;\n\t\t\t$$->opclassopts = NIL;\n\t\t\t$$->ordering = $3;\n\t\t\t$$->nulls_ordering = $4;","$$ = makeNode(IndexElem);\n\t\t\t$$->name = NULL;\n\t\t\t$$->expr = NULL;\n\t\t\t$$->indexcolname = NULL;\n\t\t\t$$->collation = $1;\n\t\t\t$$->opclass = $2;\n\t\t\t$$->opclassopts = $3;\n\t\t\t$$->ordering = $4;\n\t\t\t$$->nulls_ordering = $5;","$$ = $2;\n\t\t\t\t\t$$->name = $1;","$$ = $2;\n\t\t\t\t\t$$->expr = $1;","$$ = $4;\n\t\t\t\t\t$$->expr = $2;","$$ = $3;","$$ = NIL;","$$ = list_make1($1);",
    "$$ = lappend($1, $3);","$$ = $2;","$$ = NIL;","$$ = SORTBY_ASC;","$$ = SORTBY_DESC;","$$ = SORTBY_DEFAULT;","$$ = SORTBY_NULLS_FIRST;","$$ = SORTBY_NULLS_LAST;",
    "$$ = SORTBY_NULLS_DEFAULT;","CreateFunctionStmt *n = makeNode(CreateFunctionStmt);\n\n\t\t\t\t\tn->is_procedure = false;\n\t\t\t\t\tn->replace = $2;\n\t\t\t\t\tn->funcname = $4;\n\t\t\t\t\tn->parameters = $5;\n\t\t\t\t\tn->returnType = $7;\n\t\t\t\t\tn->options = $8;\n\t\t\t\t\tn->sql_body = $9;\n\t\t\t\t\t$$ = (Node *) n;","CreateFunctionStmt *n = makeNode(CreateFunctionStmt);\n\n\t\t\t\t\tn->is_procedure = false;\n\t\t\t\t\tn->replace = $2;\n\t\t\t\t\tn->funcname = $4;\n\t\t\t\t\tn->parameters = mergeTableFuncParameters($5, $9);\n\t\t\t\t\tn->returnType = TableFuncTypeName($9);\n\t\t\t\t\tn->returnType->location = @7;\n\t\t\t\t\tn->options = $11;\n\t\t\t\t\tn->sql_body = $12;\n\t\t\t\t\t$$ = (Node *) n;","CreateFunctionStmt *n = makeNode(CreateFunctionStmt);\n\n\t\t\t\t\tn->is_procedure = false;\n\t\t\t\t\tn->replace = $2;\n\t\t\t\t\tn->funcname = $4;\n\t\t\t\t\tn->parameters = $5;\n\t\t\t\t\tn->returnType = NULL;\n\t\t\t\t\tn->options = $6;\n\t\t\t\t\tn->sql_body = $7;\n\t\t\t\t\t$$ = (Node *) n;","CreateFunctionStmt *n = makeNode(CreateFunctionStmt);\n\n\t\t\t\t\tn->is_procedure = true;\n\t\t\t\t\tn->replace = $2;\n\t\t\t\t\tn->funcname = $4;\n\t\t\t\t\tn->parameters = $5;\n\t\t\t\t\tn->returnType = NULL;\n\t\t\t\t\tn->options = $6;\n\t\t\t\t\tn->sql_body = $7;\n\t\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;","$$ = $2;",
    "$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = list_make1($1);","$$ = lappend($1, $3);","ObjectWithArgs *n = makeNode(ObjectWithArgs);\n\n\t\t\t\t\tn->objname = $1;\n\t\t\t\t\tn->objargs = extractArgTypes($2);\n\t\t\t\t\tn->objfuncargs = $2;\n\t\t\t\t\t$$ = n;","ObjectWithArgs *n = makeNode(ObjectWithArgs);\n\n\t\t\t\t\tn->objname = list_make1(makeString(pstrdup($1)));\n\t\t\t\t\tn->args_unspecified = true;\n\t\t\t\t\t$$ = n;","ObjectWithArgs *n = makeNode(ObjectWithArgs);\n\n\t\t\t\t\tn->objname = list_make1(makeString($1));\n\t\t\t\t\tn->args_unspecified = true;\n\t\t\t\t\t$$ = n;",
    "ObjectWithArgs *n = makeNode(ObjectWithArgs);\n\n\t\t\t\t\tn->objname = check_func_name(lcons(makeString($1), $2),\n\t\t\t\t\t\t\t\t\t\t\t\t  yyscanner);\n\t\t\t\t\tn->args_unspecified = true;\n\t\t\t\t\t$$ = n;","$$ = $2;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $3);","FunctionParameter *n = makeNode(FunctionParameter);\n\n\t\t\t\t\tn->name = $2;\n\t\t\t\t\tn->argType = $3;\n\t\t\t\t\tn->mode = $1;\n\t\t\t\t\tn->defexpr = NULL;\n\t\t\t\t\t$$ = n;","FunctionParameter *n = makeNode(FunctionParameter);\n\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\tn->argType = $3;\n\t\t\t\t\tn->mode = $2;\n\t\t\t\t\tn->defexpr = NULL;\n\t\t\t\t\t$$ = n;","FunctionParameter *n = makeNode(FunctionParameter);\n\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\tn->argType = $2;\n\t\t\t\t\tn->mode = FUNC_PARAM_DEFAULT;\n\t\t\t\t\tn->defexpr = NULL;\n\t\t\t\t\t$$ = n;",
    "FunctionParameter *n = makeNode(FunctionParameter);\n\n\t\t\t\t\tn->name = NULL;\n\t\t\t\t\tn->argType = $2;\n\t\t\t\t\tn->mode = $1;\n\t\t\t\t\tn->defexpr = NULL;\n\t\t\t\t\t$$ = n;","FunctionParameter *n = makeNode(FunctionParameter);\n\n\t\t\t\t\tn->name = NULL;\n\t\t\t\t\tn->argType = $1;\n\t\t\t\t\tn->mode = FUNC_PARAM_DEFAULT;\n\t\t\t\t\tn->defexpr = NULL;\n\t\t\t\t\t$$ = n;","$$ = FUNC_PARAM_IN;","$$ = FUNC_PARAM_OUT;","$$ = FUNC_PARAM_INOUT;","$$ = FUNC_PARAM_INOUT;","$$ = FUNC_PARAM_VARIADIC;","",
    "/* We can catch over-specified results here if we want to,\n\t\t\t\t\t * but for now better to silently swallow typmod, etc.\n\t\t\t\t\t * - thomas 2000-03-22\n\t\t\t\t\t */\n\t\t\t\t\t$$ = $1;","$$ = $1;","$$ = makeTypeNameFromNameList(lcons(makeString($1), $2));\n\t\t\t\t\t$$->pct_type = true;\n\t\t\t\t\t$$->location = @1;","$$ = makeTypeNameFromNameList(lcons(makeString($2), $3));\n\t\t\t\t\t$$->pct_type = true;\n\t\t\t\t\t$$->setof = true;\n\t\t\t\t\t$$->location = @2;","$$ = $1;","$$ = $1;\n\t\t\t\t\t$$->defexpr = $3;","$$ = $1;\n\t\t\t\t\t$$->defexpr = $3;","if (!($1->mode == FUNC_PARAM_DEFAULT ||\n\t\t\t\t\t\t  $1->mode == FUNC_PARAM_IN ||\n\t\t\t\t\t\t  $1->mode == FUNC_PARAM_VARIADIC))\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t\t errmsg(\"aggregates cannot have output arguments\"),\n\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t$$ = $1;",
    "$$ = list_make2(NIL, makeInteger(-1));","$$ = list_make2($2, makeInteger(-1));","$$ = list_make2($4, makeInteger(0));","/* this is the only case requiring consistency checking */\n\t\t\t\t\t$$ = makeOrderedSetArgs($2, $5, yyscanner);","$$ = list_make1($1);","$$ = lappend($1, $3);","ObjectWithArgs *n = makeNode(ObjectWithArgs);\n\n\t\t\t\t\tn->objname = $1;\n\t\t\t\t\tn->objargs = extractAggrArgTypes($2);\n\t\t\t\t\tn->objfuncargs = (List *) linitial($2);\n\t\t\t\t\t$$ = n;","$$ = list_make1($1);",
    "$$ = lappend($1, $3);","","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $2);","$$ = makeDefElem(\"strict\", (Node *) makeBoolean(false), @1);","$$ = makeDefElem(\"strict\", (Node *) makeBoolean(true), @1);","$$ = makeDefElem(\"strict\", (Node *) makeBoolean(true), @1);",
    "$$ = makeDefElem(\"volatility\", (Node *) makeString(\"immutable\"), @1);","$$ = makeDefElem(\"volatility\", (Node *) makeString(\"stable\"), @1);","$$ = makeDefElem(\"volatility\", (Node *) makeString(\"volatile\"), @1);","$$ = makeDefElem(\"security\", (Node *) makeBoolean(true), @1);","$$ = makeDefElem(\"security\", (Node *) makeBoolean(false), @1);","$$ = makeDefElem(\"security\", (Node *) makeBoolean(true), @1);","$$ = makeDefElem(\"security\", (Node *) makeBoolean(false), @1);","$$ = makeDefElem(\"leakproof\", (Node *) makeBoolean(true), @1);",
    "$$ = makeDefElem(\"leakproof\", (Node *) makeBoolean(false), @1);","$$ = makeDefElem(\"cost\", (Node *) $2, @1);","$$ = makeDefElem(\"rows\", (Node *) $2, @1);","$$ = makeDefElem(\"support\", (Node *) $2, @1);","/* we abuse the normal content of a DefElem here */\n\t\t\t\t\t$$ = makeDefElem(\"set\", (Node *) $1, @1);","$$ = makeDefElem(\"parallel\", (Node *) makeString($2), @1);","$$ = makeDefElem(\"as\", (Node *) $2, @1);","$$ = makeDefElem(\"language\", (Node *) makeString($2), @1);",
    "$$ = makeDefElem(\"transform\", (Node *) $2, @1);","$$ = makeDefElem(\"window\", (Node *) makeBoolean(true), @1);","$$ = $1;","$$ = list_make1(makeString($1));","$$ = list_make2(makeString($1), makeString($3));","ReturnStmt *r = makeNode(ReturnStmt);\n\n\t\t\t\t\tr->returnval = (Node *) $2;\n\t\t\t\t\t$$ = (Node *) r;","$$ = $1;","/*\n\t\t\t\t\t * A compound statement is stored as a single-item list\n\t\t\t\t\t * containing the list of statements as its member.  That\n\t\t\t\t\t * way, the parse analysis code can tell apart an empty\n\t\t\t\t\t * body from no body at all.\n\t\t\t\t\t */\n\t\t\t\t\t$$ = (Node *) list_make1($3);",
    "$$ = NULL;","/* As in stmtmulti, discard empty statements */\n\t\t\t\t\tif ($2 != NULL)\n\t\t\t\t\t\t$$ = lappend($1, $2);\n\t\t\t\t\telse\n\t\t\t\t\t\t$$ = $1;","$$ = NIL;","","","$$ = list_make1($3);","$$ = lappend($1, $5);","$$ = $2;",
    "$$ = NIL;","FunctionParameter *n = makeNode(FunctionParameter);\n\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\tn->argType = $2;\n\t\t\t\t\tn->mode = FUNC_PARAM_TABLE;\n\t\t\t\t\tn->defexpr = NULL;\n\t\t\t\t\t$$ = n;","$$ = list_make1($1);","$$ = lappend($1, $3);","AlterFunctionStmt *n = makeNode(AlterFunctionStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_FUNCTION;\n\t\t\t\t\tn->func = $3;\n\t\t\t\t\tn->actions = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterFunctionStmt *n = makeNode(AlterFunctionStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_PROCEDURE;\n\t\t\t\t\tn->func = $3;\n\t\t\t\t\tn->actions = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterFunctionStmt *n = makeNode(AlterFunctionStmt);\n\n\t\t\t\t\tn->objtype = OBJECT_ROUTINE;\n\t\t\t\t\tn->func = $3;\n\t\t\t\t\tn->actions = $4;\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make1($1);",
    "$$ = lappend($1, $2);","","","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_FUNCTION;\n\t\t\t\t\tn->objects = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_FUNCTION;\n\t\t\t\t\tn->objects = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_PROCEDURE;\n\t\t\t\t\tn->objects = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_PROCEDURE;\n\t\t\t\t\tn->objects = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_ROUTINE;\n\t\t\t\t\tn->objects = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_ROUTINE;\n\t\t\t\t\tn->objects = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_AGGREGATE;\n\t\t\t\t\tn->objects = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_AGGREGATE;\n\t\t\t\t\tn->objects = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_OPERATOR;\n\t\t\t\t\tn->objects = $3;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_OPERATOR;\n\t\t\t\t\tn->objects = $5;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","ereport(ERROR,\n\t\t\t\t\t\t   (errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\terrmsg(\"missing argument\"),\n\t\t\t\t\t\t\terrhint(\"Use NONE to denote the missing argument of a unary operator.\"),\n\t\t\t\t\t\t\tparser_errposition(@3)));","$$ = list_make2($2, $4);","$$ = list_make2(NULL, $4);",
    "$$ = list_make2($2, NULL);","$$ = list_make1(makeString($1));","$$ = lcons(makeString($1), $3);","$$ = list_make1($1);","$$ = lappend($1, $3);","ObjectWithArgs *n = makeNode(ObjectWithArgs);\n\n\t\t\t\t\tn->objname = $1;\n\t\t\t\t\tn->objargs = $2;\n\t\t\t\t\t$$ = n;","DoStmt *n = makeNode(DoStmt);\n\n\t\t\t\t\tn->args = $2;\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make1($1);",
    "$$ = lappend($1, $2);","$$ = makeDefElem(\"as\", (Node *) makeString($1), @1);","$$ = makeDefElem(\"language\", (Node *) makeString($2), @1);","CreateCastStmt *n = makeNode(CreateCastStmt);\n\n\t\t\t\t\tn->sourcetype = $4;\n\t\t\t\t\tn->targettype = $6;\n\t\t\t\t\tn->func = $10;\n\t\t\t\t\tn->context = (CoercionContext) $11;\n\t\t\t\t\tn->inout = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateCastStmt *n = makeNode(CreateCastStmt);\n\n\t\t\t\t\tn->sourcetype = $4;\n\t\t\t\t\tn->targettype = $6;\n\t\t\t\t\tn->func = NULL;\n\t\t\t\t\tn->context = (CoercionContext) $10;\n\t\t\t\t\tn->inout = false;\n\t\t\t\t\t$$ = (Node *) n;","CreateCastStmt *n = makeNode(CreateCastStmt);\n\n\t\t\t\t\tn->sourcetype = $4;\n\t\t\t\t\tn->targettype = $6;\n\t\t\t\t\tn->func = NULL;\n\t\t\t\t\tn->context = (CoercionContext) $10;\n\t\t\t\t\tn->inout = true;\n\t\t\t\t\t$$ = (Node *) n;","$$ = COERCION_IMPLICIT;","$$ = COERCION_ASSIGNMENT;",
    "$$ = COERCION_EXPLICIT;","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_CAST;\n\t\t\t\t\tn->objects = list_make1(list_make2($5, $7));\n\t\t\t\t\tn->behavior = $9;\n\t\t\t\t\tn->missing_ok = $3;\n\t\t\t\t\tn->concurrent = false;\n\t\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;","CreateTransformStmt *n = makeNode(CreateTransformStmt);\n\n\t\t\t\t\tn->replace = $2;\n\t\t\t\t\tn->type_name = $5;\n\t\t\t\t\tn->lang = $7;\n\t\t\t\t\tn->fromsql = linitial($9);\n\t\t\t\t\tn->tosql = lsecond($9);\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make2($5, $11);","$$ = list_make2($11, $5);","$$ = list_make2($5, NULL);",
    "$$ = list_make2(NULL, $5);","DropStmt *n = makeNode(DropStmt);\n\n\t\t\t\t\tn->removeType = OBJECT_TRANSFORM;\n\t\t\t\t\tn->objects = list_make1(list_make2($5, makeString($7)));\n\t\t\t\t\tn->behavior = $8;\n\t\t\t\t\tn->missing_ok = $3;\n\t\t\t\t\t$$ = (Node *) n;","ReindexStmt *n = makeNode(ReindexStmt);\n\n\t\t\t\t\tn->kind = $3;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->name = NULL;\n\t\t\t\t\tn->params = $2;\n\t\t\t\t\tif ($4)\n\t\t\t\t\t\tn->params = lappend(n->params,\n\t\t\t\t\t\t\t\t\t\t\tmakeDefElem(\"concurrently\", NULL, @4));\n\t\t\t\t\t$$ = (Node *) n;","ReindexStmt *n = makeNode(ReindexStmt);\n\n\t\t\t\t\tn->kind = REINDEX_OBJECT_SCHEMA;\n\t\t\t\t\tn->relation = NULL;\n\t\t\t\t\tn->name = $5;\n\t\t\t\t\tn->params = $2;\n\t\t\t\t\tif ($4)\n\t\t\t\t\t\tn->params = lappend(n->params,\n\t\t\t\t\t\t\t\t\t\t\tmakeDefElem(\"concurrently\", NULL, @4));\n\t\t\t\t\t$$ = (Node *) n;","ReindexStmt *n = makeNode(ReindexStmt);\n\n\t\t\t\t\tn->kind = $3;\n\t\t\t\t\tn->relation = NULL;\n\t\t\t\t\tn->name = $5;\n\t\t\t\t\tn->params = $2;\n\t\t\t\t\tif ($4)\n\t\t\t\t\t\tn->params = lappend(n->params,\n\t\t\t\t\t\t\t\t\t\t\tmakeDefElem(\"concurrently\", NULL, @4));\n\t\t\t\t\t$$ = (Node *) n;","$$ = REINDEX_OBJECT_INDEX;","$$ = REINDEX_OBJECT_TABLE;","$$ = REINDEX_OBJECT_SYSTEM;",
    "$$ = REINDEX_OBJECT_DATABASE;","$$ = $2;","$$ = NULL;","AlterTableSpaceOptionsStmt *n =\n\t\t\t\t\t\tmakeNode(AlterTableSpaceOptionsStmt);\n\n\t\t\t\t\tn->tablespacename = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\tn->isReset = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTableSpaceOptionsStmt *n =\n\t\t\t\t\t\tmakeNode(AlterTableSpaceOptionsStmt);\n\n\t\t\t\t\tn->tablespacename = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\tn->isReset = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_AGGREGATE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_COLLATION;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_CONVERSION;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_DATABASE;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_DOMAIN;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_DOMCONSTRAINT;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->subname = $6;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_FDW;\n\t\t\t\t\tn->object = (Node *) makeString($5);\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_FUNCTION;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_ROLE;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_LANGUAGE;\n\t\t\t\t\tn->object = (Node *) makeString($4);\n\t\t\t\t\tn->newname = $7;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_OPCLASS;\n\t\t\t\t\tn->object = (Node *) lcons(makeString($6), $4);\n\t\t\t\t\tn->newname = $9;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_OPFAMILY;\n\t\t\t\t\tn->object = (Node *) lcons(makeString($6), $4);\n\t\t\t\t\tn->newname = $9;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_POLICY;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_POLICY;\n\t\t\t\t\tn->relation = $7;\n\t\t\t\t\tn->subname = $5;\n\t\t\t\t\tn->newname = $10;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_PROCEDURE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_PUBLICATION;\n\t\t\t\t\tn->object = (Node *) makeString($3);\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_ROUTINE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_SCHEMA;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_FOREIGN_SERVER;\n\t\t\t\t\tn->object = (Node *) makeString($3);\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_SUBSCRIPTION;\n\t\t\t\t\tn->object = (Node *) makeString($3);\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TABLE;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TABLE;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_SEQUENCE;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_SEQUENCE;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_VIEW;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_VIEW;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_MATVIEW;\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $7;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_MATVIEW;\n\t\t\t\t\tn->relation = $6;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $9;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_INDEX;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_INDEX;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_FOREIGN_TABLE;\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $7;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_FOREIGN_TABLE;\n\t\t\t\t\tn->relation = $6;\n\t\t\t\t\tn->subname = NULL;\n\t\t\t\t\tn->newname = $9;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_COLUMN;\n\t\t\t\t\tn->relationType = OBJECT_TABLE;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->subname = $6;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_COLUMN;\n\t\t\t\t\tn->relationType = OBJECT_TABLE;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->subname = $8;\n\t\t\t\t\tn->newname = $10;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_COLUMN;\n\t\t\t\t\tn->relationType = OBJECT_VIEW;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->subname = $6;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_COLUMN;\n\t\t\t\t\tn->relationType = OBJECT_VIEW;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->subname = $8;\n\t\t\t\t\tn->newname = $10;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_COLUMN;\n\t\t\t\t\tn->relationType = OBJECT_MATVIEW;\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->subname = $7;\n\t\t\t\t\tn->newname = $9;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_COLUMN;\n\t\t\t\t\tn->relationType = OBJECT_MATVIEW;\n\t\t\t\t\tn->relation = $6;\n\t\t\t\t\tn->subname = $9;\n\t\t\t\t\tn->newname = $11;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TABCONSTRAINT;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->subname = $6;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TABCONSTRAINT;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->subname = $8;\n\t\t\t\t\tn->newname = $10;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_COLUMN;\n\t\t\t\t\tn->relationType = OBJECT_FOREIGN_TABLE;\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->subname = $7;\n\t\t\t\t\tn->newname = $9;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_COLUMN;\n\t\t\t\t\tn->relationType = OBJECT_FOREIGN_TABLE;\n\t\t\t\t\tn->relation = $6;\n\t\t\t\t\tn->subname = $9;\n\t\t\t\t\tn->newname = $11;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_RULE;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TRIGGER;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_EVENT_TRIGGER;\n\t\t\t\t\tn->object = (Node *) makeString($4);\n\t\t\t\t\tn->newname = $7;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_ROLE;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_ROLE;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TABLESPACE;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_STATISTIC_EXT;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TSPARSER;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TSDICTIONARY;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TSTEMPLATE;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TSCONFIGURATION;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_TYPE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newname = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","RenameStmt *n = makeNode(RenameStmt);\n\n\t\t\t\t\tn->renameType = OBJECT_ATTRIBUTE;\n\t\t\t\t\tn->relationType = OBJECT_TYPE;\n\t\t\t\t\tn->relation = makeRangeVarFromAnyName($3, @3, yyscanner);\n\t\t\t\t\tn->subname = $6;\n\t\t\t\t\tn->newname = $8;\n\t\t\t\t\tn->behavior = $9;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","","","$$ = 1;","$$ = 0;",
    "AlterObjectDependsStmt *n = makeNode(AlterObjectDependsStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_FUNCTION;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->extname = makeString($8);\n\t\t\t\t\tn->remove = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectDependsStmt *n = makeNode(AlterObjectDependsStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_PROCEDURE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->extname = makeString($8);\n\t\t\t\t\tn->remove = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectDependsStmt *n = makeNode(AlterObjectDependsStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_ROUTINE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->extname = makeString($8);\n\t\t\t\t\tn->remove = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectDependsStmt *n = makeNode(AlterObjectDependsStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TRIGGER;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->object = (Node *) list_make1(makeString($3));\n\t\t\t\t\tn->extname = makeString($10);\n\t\t\t\t\tn->remove = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectDependsStmt *n = makeNode(AlterObjectDependsStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_MATVIEW;\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->extname = makeString($9);\n\t\t\t\t\tn->remove = $5;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectDependsStmt *n = makeNode(AlterObjectDependsStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_INDEX;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->extname = makeString($8);\n\t\t\t\t\tn->remove = $4;\n\t\t\t\t\t$$ = (Node *) n;","$$ = true;","$$ = false;",
    "AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_AGGREGATE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_COLLATION;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_CONVERSION;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_DOMAIN;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_EXTENSION;\n\t\t\t\t\tn->object = (Node *) makeString($3);\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_FUNCTION;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_OPERATOR;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_OPCLASS;\n\t\t\t\t\tn->object = (Node *) lcons(makeString($6), $4);\n\t\t\t\t\tn->newschema = $9;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_OPFAMILY;\n\t\t\t\t\tn->object = (Node *) lcons(makeString($6), $4);\n\t\t\t\t\tn->newschema = $9;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_PROCEDURE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_ROUTINE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TABLE;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TABLE;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->newschema = $8;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_STATISTIC_EXT;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TSPARSER;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->newschema = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TSDICTIONARY;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->newschema = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TSTEMPLATE;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->newschema = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TSCONFIGURATION;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->newschema = $8;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_SEQUENCE;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_SEQUENCE;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->newschema = $8;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_VIEW;\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_VIEW;\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->newschema = $8;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_MATVIEW;\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->newschema = $7;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_MATVIEW;\n\t\t\t\t\tn->relation = $6;\n\t\t\t\t\tn->newschema = $9;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_FOREIGN_TABLE;\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->newschema = $7;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_FOREIGN_TABLE;\n\t\t\t\t\tn->relation = $6;\n\t\t\t\t\tn->newschema = $9;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterObjectSchemaStmt *n = makeNode(AlterObjectSchemaStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TYPE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newschema = $6;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterOperatorStmt *n = makeNode(AlterOperatorStmt);\n\n\t\t\t\t\tn->opername = $3;\n\t\t\t\t\tn->options = $6;\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeDefElem($1, NULL, @1);","$$ = makeDefElem($1, (Node *) $3, @1);",
    "$$ = (Node *) $1;","$$ = (Node *) makeString(pstrdup($1));","$$ = (Node *) $1;","$$ = (Node *) $1;","$$ = (Node *) makeString($1);","AlterTypeStmt *n = makeNode(AlterTypeStmt);\n\n\t\t\t\t\tn->typeName = $3;\n\t\t\t\t\tn->options = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_AGGREGATE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_COLLATION;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_CONVERSION;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_DATABASE;\n\t\t\t\t\tn->object = (Node *) makeString($3);\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_DOMAIN;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_FUNCTION;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_LANGUAGE;\n\t\t\t\t\tn->object = (Node *) makeString($4);\n\t\t\t\t\tn->newowner = $7;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_LARGEOBJECT;\n\t\t\t\t\tn->object = (Node *) $4;\n\t\t\t\t\tn->newowner = $7;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_OPERATOR;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_OPCLASS;\n\t\t\t\t\tn->object = (Node *) lcons(makeString($6), $4);\n\t\t\t\t\tn->newowner = $9;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_OPFAMILY;\n\t\t\t\t\tn->object = (Node *) lcons(makeString($6), $4);\n\t\t\t\t\tn->newowner = $9;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_PROCEDURE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_ROUTINE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_SCHEMA;\n\t\t\t\t\tn->object = (Node *) makeString($3);\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TYPE;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TABLESPACE;\n\t\t\t\t\tn->object = (Node *) makeString($3);\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_STATISTIC_EXT;\n\t\t\t\t\tn->object = (Node *) $3;\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TSDICTIONARY;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->newowner = $8;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_TSCONFIGURATION;\n\t\t\t\t\tn->object = (Node *) $5;\n\t\t\t\t\tn->newowner = $8;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_FDW;\n\t\t\t\t\tn->object = (Node *) makeString($5);\n\t\t\t\t\tn->newowner = $8;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_FOREIGN_SERVER;\n\t\t\t\t\tn->object = (Node *) makeString($3);\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_EVENT_TRIGGER;\n\t\t\t\t\tn->object = (Node *) makeString($4);\n\t\t\t\t\tn->newowner = $7;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_PUBLICATION;\n\t\t\t\t\tn->object = (Node *) makeString($3);\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterOwnerStmt *n = makeNode(AlterOwnerStmt);\n\n\t\t\t\t\tn->objectType = OBJECT_SUBSCRIPTION;\n\t\t\t\t\tn->object = (Node *) makeString($3);\n\t\t\t\t\tn->newowner = $6;\n\t\t\t\t\t$$ = (Node *) n;","CreatePublicationStmt *n = makeNode(CreatePublicationStmt);\n\n\t\t\t\t\tn->pubname = $3;\n\t\t\t\t\tn->options = $4;\n\t\t\t\t\t$$ = (Node *) n;","CreatePublicationStmt *n = makeNode(CreatePublicationStmt);\n\n\t\t\t\t\tn->pubname = $3;\n\t\t\t\t\tn->options = $7;\n\t\t\t\t\tn->for_all_tables = true;\n\t\t\t\t\t$$ = (Node *) n;",
    "CreatePublicationStmt *n = makeNode(CreatePublicationStmt);\n\n\t\t\t\t\tn->pubname = $3;\n\t\t\t\t\tn->options = $6;\n\t\t\t\t\tn->pubobjects = (List *) $5;\n\t\t\t\t\tpreprocess_pubobj_list(n->pubobjects, yyscanner);\n\t\t\t\t\t$$ = (Node *) n;","$$ = makeNode(PublicationObjSpec);\n\t\t\t\t\t$$->pubobjtype = PUBLICATIONOBJ_TABLE;\n\t\t\t\t\t$$->pubtable = makeNode(PublicationTable);\n\t\t\t\t\t$$->pubtable->relation = $2;\n\t\t\t\t\t$$->pubtable->columns = $3;\n\t\t\t\t\t$$->pubtable->whereClause = $4;","$$ = makeNode(PublicationObjSpec);\n\t\t\t\t\t$$->pubobjtype = PUBLICATIONOBJ_TABLES_IN_SCHEMA;\n\t\t\t\t\t$$->name = $4;\n\t\t\t\t\t$$->location = @4;","$$ = makeNode(PublicationObjSpec);\n\t\t\t\t\t$$->pubobjtype = PUBLICATIONOBJ_TABLES_IN_CUR_SCHEMA;\n\t\t\t\t\t$$->location = @4;","$$ = makeNode(PublicationObjSpec);\n\t\t\t\t\t$$->pubobjtype = PUBLICATIONOBJ_CONTINUATION;\n\t\t\t\t\t/*\n\t\t\t\t\t * If either a row filter or column list is specified, create\n\t\t\t\t\t * a PublicationTable object.\n\t\t\t\t\t */\n\t\t\t\t\tif ($2 || $3)\n\t\t\t\t\t{\n\t\t\t\t\t\t/*\n\t\t\t\t\t\t * The OptWhereClause must be stored here but it is\n\t\t\t\t\t\t * valid only for tables. For non-table objects, an\n\t\t\t\t\t\t * error will be thrown later via\n\t\t\t\t\t\t * preprocess_pubobj_list().\n\t\t\t\t\t\t */\n\t\t\t\t\t\t$$->pubtable = makeNode(PublicationTable);\n\t\t\t\t\t\t$$->pubtable->relation = makeRangeVar(NULL, $1, @1);\n\t\t\t\t\t\t$$->pubtable->columns = $2;\n\t\t\t\t\t\t$$->pubtable->whereClause = $3;\n\t\t\t\t\t}\n\t\t\t\t\telse\n\t\t\t\t\t{\n\t\t\t\t\t\t$$->name = $1;\n\t\t\t\t\t}\n\t\t\t\t\t$$->location = @1;","$$ = makeNode(PublicationObjSpec);\n\t\t\t\t\t$$->pubobjtype = PUBLICATIONOBJ_CONTINUATION;\n\t\t\t\t\t$$->pubtable = makeNode(PublicationTable);\n\t\t\t\t\t$$->pubtable->relation = makeRangeVarFromQualifiedName($1, $2, @1, yyscanner);\n\t\t\t\t\t$$->pubtable->columns = $3;\n\t\t\t\t\t$$->pubtable->whereClause = $4;\n\t\t\t\t\t$$->location = @1;","$$ = makeNode(PublicationObjSpec);\n\t\t\t\t\t$$->pubobjtype = PUBLICATIONOBJ_CONTINUATION;\n\t\t\t\t\t$$->pubtable = makeNode(PublicationTable);\n\t\t\t\t\t$$->pubtable->relation = $1;\n\t\t\t\t\t$$->pubtable->columns = $2;\n\t\t\t\t\t$$->pubtable->whereClause = $3;","$$ = makeNode(PublicationObjSpec);\n\t\t\t\t\t$$->pubobjtype = PUBLICATIONOBJ_CONTINUATION;\n\t\t\t\t\t$$->location = @1;",
    "$$ = list_make1($1);","$$ = lappend($1, $3);","AlterPublicationStmt *n = makeNode(AlterPublicationStmt);\n\n\t\t\t\t\tn->pubname = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;","AlterPublicationStmt *n = makeNode(AlterPublicationStmt);\n\n\t\t\t\t\tn->pubname = $3;\n\t\t\t\t\tn->pubobjects = $5;\n\t\t\t\t\tpreprocess_pubobj_list(n->pubobjects, yyscanner);\n\t\t\t\t\tn->action = AP_AddObjects;\n\t\t\t\t\t$$ = (Node *) n;","AlterPublicationStmt *n = makeNode(AlterPublicationStmt);\n\n\t\t\t\t\tn->pubname = $3;\n\t\t\t\t\tn->pubobjects = $5;\n\t\t\t\t\tpreprocess_pubobj_list(n->pubobjects, yyscanner);\n\t\t\t\t\tn->action = AP_SetObjects;\n\t\t\t\t\t$$ = (Node *) n;","AlterPublicationStmt *n = makeNode(AlterPublicationStmt);\n\n\t\t\t\t\tn->pubname = $3;\n\t\t\t\t\tn->pubobjects = $5;\n\t\t\t\t\tpreprocess_pubobj_list(n->pubobjects, yyscanner);\n\t\t\t\t\tn->action = AP_DropObjects;\n\t\t\t\t\t$$ = (Node *) n;","CreateSubscriptionStmt *n =\n\t\t\t\t\t\tmakeNode(CreateSubscriptionStmt);\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->conninfo = $5;\n\t\t\t\t\tn->publication = $7;\n\t\t\t\t\tn->options = $8;\n\t\t\t\t\t$$ = (Node *) n;","AlterSubscriptionStmt *n =\n\t\t\t\t\t\tmakeNode(AlterSubscriptionStmt);\n\n\t\t\t\t\tn->kind = ALTER_SUBSCRIPTION_OPTIONS;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterSubscriptionStmt *n =\n\t\t\t\t\t\tmakeNode(AlterSubscriptionStmt);\n\n\t\t\t\t\tn->kind = ALTER_SUBSCRIPTION_CONNECTION;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->conninfo = $5;\n\t\t\t\t\t$$ = (Node *) n;","AlterSubscriptionStmt *n =\n\t\t\t\t\t\tmakeNode(AlterSubscriptionStmt);\n\n\t\t\t\t\tn->kind = ALTER_SUBSCRIPTION_REFRESH;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->options = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterSubscriptionStmt *n =\n\t\t\t\t\t\tmakeNode(AlterSubscriptionStmt);\n\n\t\t\t\t\tn->kind = ALTER_SUBSCRIPTION_ADD_PUBLICATION;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->publication = $6;\n\t\t\t\t\tn->options = $7;\n\t\t\t\t\t$$ = (Node *) n;","AlterSubscriptionStmt *n =\n\t\t\t\t\t\tmakeNode(AlterSubscriptionStmt);\n\n\t\t\t\t\tn->kind = ALTER_SUBSCRIPTION_DROP_PUBLICATION;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->publication = $6;\n\t\t\t\t\tn->options = $7;\n\t\t\t\t\t$$ = (Node *) n;","AlterSubscriptionStmt *n =\n\t\t\t\t\t\tmakeNode(AlterSubscriptionStmt);\n\n\t\t\t\t\tn->kind = ALTER_SUBSCRIPTION_SET_PUBLICATION;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->publication = $6;\n\t\t\t\t\tn->options = $7;\n\t\t\t\t\t$$ = (Node *) n;","AlterSubscriptionStmt *n =\n\t\t\t\t\t\tmakeNode(AlterSubscriptionStmt);\n\n\t\t\t\t\tn->kind = ALTER_SUBSCRIPTION_ENABLED;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->options = list_make1(makeDefElem(\"enabled\",\n\t\t\t\t\t\t\t\t\t\t\t(Node *) makeBoolean(true), @1));\n\t\t\t\t\t$$ = (Node *) n;","AlterSubscriptionStmt *n =\n\t\t\t\t\t\tmakeNode(AlterSubscriptionStmt);\n\n\t\t\t\t\tn->kind = ALTER_SUBSCRIPTION_ENABLED;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->options = list_make1(makeDefElem(\"enabled\",\n\t\t\t\t\t\t\t\t\t\t\t(Node *) makeBoolean(false), @1));\n\t\t\t\t\t$$ = (Node *) n;","AlterSubscriptionStmt *n =\n\t\t\t\t\t\tmakeNode(AlterSubscriptionStmt);\n\n\t\t\t\t\tn->kind = ALTER_SUBSCRIPTION_SKIP;\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;",
    "DropSubscriptionStmt *n = makeNode(DropSubscriptionStmt);\n\n\t\t\t\t\tn->subname = $3;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->behavior = $4;\n\t\t\t\t\t$$ = (Node *) n;","DropSubscriptionStmt *n = makeNode(DropSubscriptionStmt);\n\n\t\t\t\t\tn->subname = $5;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->behavior = $6;\n\t\t\t\t\t$$ = (Node *) n;","RuleStmt   *n = makeNode(RuleStmt);\n\n\t\t\t\t\tn->replace = $2;\n\t\t\t\t\tn->relation = $9;\n\t\t\t\t\tn->rulename = $4;\n\t\t\t\t\tn->whereClause = $10;\n\t\t\t\t\tn->event = $7;\n\t\t\t\t\tn->instead = $12;\n\t\t\t\t\tn->actions = $13;\n\t\t\t\t\t$$ = (Node *) n;","$$ = NIL;","$$ = list_make1($1);","$$ = $2;","if ($3 != NULL)\n\t\t\t\t\t$$ = lappend($1, $3);\n\t\t\t\t  else\n\t\t\t\t\t$$ = $1;","if ($1 != NULL)\n\t\t\t\t\t$$ = list_make1($1);\n\t\t\t\t  else\n\t\t\t\t\t$$ = NIL;",
    "","","","","","$$ = $1;","$$ = NULL;","$$ = CMD_SELECT;",
    "$$ = CMD_UPDATE;","$$ = CMD_DELETE;","$$ = CMD_INSERT;","$$ = true;","$$ = false;","$$ = false;","NotifyStmt *n = makeNode(NotifyStmt);\n\n\t\t\t\t\tn->conditionname = $2;\n\t\t\t\t\tn->payload = $3;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;",
    "$$ = NULL;","ListenStmt *n = makeNode(ListenStmt);\n\n\t\t\t\t\tn->conditionname = $2;\n\t\t\t\t\t$$ = (Node *) n;","UnlistenStmt *n = makeNode(UnlistenStmt);\n\n\t\t\t\t\tn->conditionname = $2;\n\t\t\t\t\t$$ = (Node *) n;","UnlistenStmt *n = makeNode(UnlistenStmt);\n\n\t\t\t\t\tn->conditionname = NULL;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_ROLLBACK;\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\tn->chain = $3;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_START;\n\t\t\t\t\tn->options = $3;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_COMMIT;\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\tn->chain = $3;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_ROLLBACK;\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\tn->chain = $3;\n\t\t\t\t\t$$ = (Node *) n;",
    "TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_SAVEPOINT;\n\t\t\t\t\tn->savepoint_name = $2;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_RELEASE;\n\t\t\t\t\tn->savepoint_name = $3;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_RELEASE;\n\t\t\t\t\tn->savepoint_name = $2;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_ROLLBACK_TO;\n\t\t\t\t\tn->savepoint_name = $5;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_ROLLBACK_TO;\n\t\t\t\t\tn->savepoint_name = $4;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_PREPARE;\n\t\t\t\t\tn->gid = $3;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_COMMIT_PREPARED;\n\t\t\t\t\tn->gid = $3;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_ROLLBACK_PREPARED;\n\t\t\t\t\tn->gid = $3;\n\t\t\t\t\t$$ = (Node *) n;",
    "TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_BEGIN;\n\t\t\t\t\tn->options = $3;\n\t\t\t\t\t$$ = (Node *) n;","TransactionStmt *n = makeNode(TransactionStmt);\n\n\t\t\t\t\tn->kind = TRANS_STMT_COMMIT;\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\tn->chain = $3;\n\t\t\t\t\t$$ = (Node *) n;","","","","$$ = makeDefElem(\"transaction_isolation\",\n\t\t\t\t\t\t\t\t\t   makeStringConst($3, @3), @1);","$$ = makeDefElem(\"transaction_read_only\",\n\t\t\t\t\t\t\t\t\t   makeIntConst(true, @1), @1);","$$ = makeDefElem(\"transaction_read_only\",\n\t\t\t\t\t\t\t\t\t   makeIntConst(false, @1), @1);",
    "$$ = makeDefElem(\"transaction_deferrable\",\n\t\t\t\t\t\t\t\t\t   makeIntConst(true, @1), @1);","$$ = makeDefElem(\"transaction_deferrable\",\n\t\t\t\t\t\t\t\t\t   makeIntConst(false, @1), @1);","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = lappend($1, $2);","","$$ = NIL;","$$ = true;",
    "$$ = false;","$$ = false;","ViewStmt   *n = makeNode(ViewStmt);\n\n\t\t\t\t\tn->view = $4;\n\t\t\t\t\tn->view->relpersistence = $2;\n\t\t\t\t\tn->aliases = $5;\n\t\t\t\t\tn->query = $8;\n\t\t\t\t\tn->replace = false;\n\t\t\t\t\tn->options = $6;\n\t\t\t\t\tn->withCheckOption = $9;\n\t\t\t\t\t$$ = (Node *) n;","ViewStmt   *n = makeNode(ViewStmt);\n\n\t\t\t\t\tn->view = $6;\n\t\t\t\t\tn->view->relpersistence = $4;\n\t\t\t\t\tn->aliases = $7;\n\t\t\t\t\tn->query = $10;\n\t\t\t\t\tn->replace = true;\n\t\t\t\t\tn->options = $8;\n\t\t\t\t\tn->withCheckOption = $11;\n\t\t\t\t\t$$ = (Node *) n;","ViewStmt   *n = makeNode(ViewStmt);\n\n\t\t\t\t\tn->view = $5;\n\t\t\t\t\tn->view->relpersistence = $2;\n\t\t\t\t\tn->aliases = $7;\n\t\t\t\t\tn->query = makeRecursiveViewSelect(n->view->relname, n->aliases, $11);\n\t\t\t\t\tn->replace = false;\n\t\t\t\t\tn->options = $9;\n\t\t\t\t\tn->withCheckOption = $12;\n\t\t\t\t\tif (n->withCheckOption != NO_CHECK_OPTION)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t\t errmsg(\"WITH CHECK OPTION not supported on recursive views\"),\n\t\t\t\t\t\t\t\t parser_errposition(@12)));\n\t\t\t\t\t$$ = (Node *) n;","ViewStmt   *n = makeNode(ViewStmt);\n\n\t\t\t\t\tn->view = $7;\n\t\t\t\t\tn->view->relpersistence = $4;\n\t\t\t\t\tn->aliases = $9;\n\t\t\t\t\tn->query = makeRecursiveViewSelect(n->view->relname, n->aliases, $13);\n\t\t\t\t\tn->replace = true;\n\t\t\t\t\tn->options = $11;\n\t\t\t\t\tn->withCheckOption = $14;\n\t\t\t\t\tif (n->withCheckOption != NO_CHECK_OPTION)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t\t errmsg(\"WITH CHECK OPTION not supported on recursive views\"),\n\t\t\t\t\t\t\t\t parser_errposition(@14)));\n\t\t\t\t\t$$ = (Node *) n;","$$ = CASCADED_CHECK_OPTION;","$$ = CASCADED_CHECK_OPTION;",
    "$$ = LOCAL_CHECK_OPTION;","$$ = NO_CHECK_OPTION;","LoadStmt   *n = makeNode(LoadStmt);\n\n\t\t\t\t\tn->filename = $2;\n\t\t\t\t\t$$ = (Node *) n;","CreatedbStmt *n = makeNode(CreatedbStmt);\n\n\t\t\t\t\tn->dbname = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $2);",
    "$$ = makeDefElem($1, $3, @1);","$$ = makeDefElem($1, (Node *) makeString($3), @1);","$$ = makeDefElem($1, NULL, @1);","$$ = $1;","$$ = pstrdup(\"connection_limit\");","$$ = pstrdup($1);","$$ = pstrdup($1);","$$ = pstrdup($1);",
    "$$ = pstrdup($1);","$$ = pstrdup($1);","","","AlterDatabaseStmt *n = makeNode(AlterDatabaseStmt);\n\n\t\t\t\t\tn->dbname = $3;\n\t\t\t\t\tn->options = $5;\n\t\t\t\t\t$$ = (Node *) n;","AlterDatabaseStmt *n = makeNode(AlterDatabaseStmt);\n\n\t\t\t\t\tn->dbname = $3;\n\t\t\t\t\tn->options = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterDatabaseStmt *n = makeNode(AlterDatabaseStmt);\n\n\t\t\t\t\tn->dbname = $3;\n\t\t\t\t\tn->options = list_make1(makeDefElem(\"tablespace\",\n\t\t\t\t\t\t\t\t\t\t\t\t\t\t(Node *) makeString($6), @6));\n\t\t\t\t\t$$ = (Node *) n;","AlterDatabaseRefreshCollStmt *n = makeNode(AlterDatabaseRefreshCollStmt);\n\n\t\t\t\t\tn->dbname = $3;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterDatabaseSetStmt *n = makeNode(AlterDatabaseSetStmt);\n\n\t\t\t\t\tn->dbname = $3;\n\t\t\t\t\tn->setstmt = $4;\n\t\t\t\t\t$$ = (Node *) n;","DropdbStmt *n = makeNode(DropdbStmt);\n\n\t\t\t\t\tn->dbname = $3;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->options = NULL;\n\t\t\t\t\t$$ = (Node *) n;","DropdbStmt *n = makeNode(DropdbStmt);\n\n\t\t\t\t\tn->dbname = $5;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->options = NULL;\n\t\t\t\t\t$$ = (Node *) n;","DropdbStmt *n = makeNode(DropdbStmt);\n\n\t\t\t\t\tn->dbname = $3;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\tn->options = $6;\n\t\t\t\t\t$$ = (Node *) n;","DropdbStmt *n = makeNode(DropdbStmt);\n\n\t\t\t\t\tn->dbname = $5;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\tn->options = $8;\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make1((Node *) $1);","$$ = lappend($1, (Node *) $3);","$$ = makeDefElem(\"force\", NULL, @1);",
    "AlterCollationStmt *n = makeNode(AlterCollationStmt);\n\n\t\t\t\t\tn->collname = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterSystemStmt *n = makeNode(AlterSystemStmt);\n\n\t\t\t\t\tn->setstmt = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterSystemStmt *n = makeNode(AlterSystemStmt);\n\n\t\t\t\t\tn->setstmt = $4;\n\t\t\t\t\t$$ = (Node *) n;","CreateDomainStmt *n = makeNode(CreateDomainStmt);\n\n\t\t\t\t\tn->domainname = $3;\n\t\t\t\t\tn->typeName = $5;\n\t\t\t\t\tSplitColQualList($6, &n->constraints, &n->collClause,\n\t\t\t\t\t\t\t\t\t yyscanner);\n\t\t\t\t\t$$ = (Node *) n;","AlterDomainStmt *n = makeNode(AlterDomainStmt);\n\n\t\t\t\t\tn->subtype = 'T';\n\t\t\t\t\tn->typeName = $3;\n\t\t\t\t\tn->def = $4;\n\t\t\t\t\t$$ = (Node *) n;","AlterDomainStmt *n = makeNode(AlterDomainStmt);\n\n\t\t\t\t\tn->subtype = 'N';\n\t\t\t\t\tn->typeName = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterDomainStmt *n = makeNode(AlterDomainStmt);\n\n\t\t\t\t\tn->subtype = 'O';\n\t\t\t\t\tn->typeName = $3;\n\t\t\t\t\t$$ = (Node *) n;","AlterDomainStmt *n = makeNode(AlterDomainStmt);\n\n\t\t\t\t\tn->subtype = 'C';\n\t\t\t\t\tn->typeName = $3;\n\t\t\t\t\tn->def = $5;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterDomainStmt *n = makeNode(AlterDomainStmt);\n\n\t\t\t\t\tn->subtype = 'X';\n\t\t\t\t\tn->typeName = $3;\n\t\t\t\t\tn->name = $6;\n\t\t\t\t\tn->behavior = $7;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterDomainStmt *n = makeNode(AlterDomainStmt);\n\n\t\t\t\t\tn->subtype = 'X';\n\t\t\t\t\tn->typeName = $3;\n\t\t\t\t\tn->name = $8;\n\t\t\t\t\tn->behavior = $9;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterDomainStmt *n = makeNode(AlterDomainStmt);\n\n\t\t\t\t\tn->subtype = 'V';\n\t\t\t\t\tn->typeName = $3;\n\t\t\t\t\tn->name = $6;\n\t\t\t\t\t$$ = (Node *) n;","","","AlterTSDictionaryStmt *n = makeNode(AlterTSDictionaryStmt);\n\n\t\t\t\t\tn->dictname = $5;\n\t\t\t\t\tn->options = $6;\n\t\t\t\t\t$$ = (Node *) n;","AlterTSConfigurationStmt *n = makeNode(AlterTSConfigurationStmt);\n\n\t\t\t\t\tn->kind = ALTER_TSCONFIG_ADD_MAPPING;\n\t\t\t\t\tn->cfgname = $5;\n\t\t\t\t\tn->tokentype = $9;\n\t\t\t\t\tn->dicts = $11;\n\t\t\t\t\tn->override = false;\n\t\t\t\t\tn->replace = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTSConfigurationStmt *n = makeNode(AlterTSConfigurationStmt);\n\n\t\t\t\t\tn->kind = ALTER_TSCONFIG_ALTER_MAPPING_FOR_TOKEN;\n\t\t\t\t\tn->cfgname = $5;\n\t\t\t\t\tn->tokentype = $9;\n\t\t\t\t\tn->dicts = $11;\n\t\t\t\t\tn->override = true;\n\t\t\t\t\tn->replace = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "AlterTSConfigurationStmt *n = makeNode(AlterTSConfigurationStmt);\n\n\t\t\t\t\tn->kind = ALTER_TSCONFIG_REPLACE_DICT;\n\t\t\t\t\tn->cfgname = $5;\n\t\t\t\t\tn->tokentype = NIL;\n\t\t\t\t\tn->dicts = list_make2($9,$11);\n\t\t\t\t\tn->override = false;\n\t\t\t\t\tn->replace = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTSConfigurationStmt *n = makeNode(AlterTSConfigurationStmt);\n\n\t\t\t\t\tn->kind = ALTER_TSCONFIG_REPLACE_DICT_FOR_TOKEN;\n\t\t\t\t\tn->cfgname = $5;\n\t\t\t\t\tn->tokentype = $9;\n\t\t\t\t\tn->dicts = list_make2($11,$13);\n\t\t\t\t\tn->override = false;\n\t\t\t\t\tn->replace = true;\n\t\t\t\t\t$$ = (Node *) n;","AlterTSConfigurationStmt *n = makeNode(AlterTSConfigurationStmt);\n\n\t\t\t\t\tn->kind = ALTER_TSCONFIG_DROP_MAPPING;\n\t\t\t\t\tn->cfgname = $5;\n\t\t\t\t\tn->tokentype = $9;\n\t\t\t\t\tn->missing_ok = false;\n\t\t\t\t\t$$ = (Node *) n;","AlterTSConfigurationStmt *n = makeNode(AlterTSConfigurationStmt);\n\n\t\t\t\t\tn->kind = ALTER_TSCONFIG_DROP_MAPPING;\n\t\t\t\t\tn->cfgname = $5;\n\t\t\t\t\tn->tokentype = $11;\n\t\t\t\t\tn->missing_ok = true;\n\t\t\t\t\t$$ = (Node *) n;","","","CreateConversionStmt *n = makeNode(CreateConversionStmt);\n\n\t\t\t\tn->conversion_name = $4;\n\t\t\t\tn->for_encoding_name = $6;\n\t\t\t\tn->to_encoding_name = $8;\n\t\t\t\tn->func_name = $10;\n\t\t\t\tn->def = $2;\n\t\t\t\t$$ = (Node *) n;","ClusterStmt *n = makeNode(ClusterStmt);\n\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->indexname = $4;\n\t\t\t\t\tn->params = NIL;\n\t\t\t\t\tif ($2)\n\t\t\t\t\t\tn->params = lappend(n->params, makeDefElem(\"verbose\", NULL, @2));\n\t\t\t\t\t$$ = (Node *) n;",
    "ClusterStmt *n = makeNode(ClusterStmt);\n\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->indexname = $6;\n\t\t\t\t\tn->params = $3;\n\t\t\t\t\t$$ = (Node *) n;","ClusterStmt *n = makeNode(ClusterStmt);\n\n\t\t\t\t\tn->relation = NULL;\n\t\t\t\t\tn->indexname = NULL;\n\t\t\t\t\tn->params = NIL;\n\t\t\t\t\tif ($2)\n\t\t\t\t\t\tn->params = lappend(n->params, makeDefElem(\"verbose\", NULL, @2));\n\t\t\t\t\t$$ = (Node *) n;","ClusterStmt *n = makeNode(ClusterStmt);\n\n\t\t\t\t\tn->relation = $5;\n\t\t\t\t\tn->indexname = $3;\n\t\t\t\t\tn->params = NIL;\n\t\t\t\t\tif ($2)\n\t\t\t\t\t\tn->params = lappend(n->params, makeDefElem(\"verbose\", NULL, @2));\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = NULL;","VacuumStmt *n = makeNode(VacuumStmt);\n\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\tif ($2)\n\t\t\t\t\t\tn->options = lappend(n->options,\n\t\t\t\t\t\t\t\t\t\t\t makeDefElem(\"full\", NULL, @2));\n\t\t\t\t\tif ($3)\n\t\t\t\t\t\tn->options = lappend(n->options,\n\t\t\t\t\t\t\t\t\t\t\t makeDefElem(\"freeze\", NULL, @3));\n\t\t\t\t\tif ($4)\n\t\t\t\t\t\tn->options = lappend(n->options,\n\t\t\t\t\t\t\t\t\t\t\t makeDefElem(\"verbose\", NULL, @4));\n\t\t\t\t\tif ($5)\n\t\t\t\t\t\tn->options = lappend(n->options,\n\t\t\t\t\t\t\t\t\t\t\t makeDefElem(\"analyze\", NULL, @5));\n\t\t\t\t\tn->rels = $6;\n\t\t\t\t\tn->is_vacuumcmd = true;\n\t\t\t\t\t$$ = (Node *) n;","VacuumStmt *n = makeNode(VacuumStmt);\n\n\t\t\t\t\tn->options = $3;\n\t\t\t\t\tn->rels = $5;\n\t\t\t\t\tn->is_vacuumcmd = true;\n\t\t\t\t\t$$ = (Node *) n;","VacuumStmt *n = makeNode(VacuumStmt);\n\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\tif ($2)\n\t\t\t\t\t\tn->options = lappend(n->options,\n\t\t\t\t\t\t\t\t\t\t\t makeDefElem(\"verbose\", NULL, @2));\n\t\t\t\t\tn->rels = $3;\n\t\t\t\t\tn->is_vacuumcmd = false;\n\t\t\t\t\t$$ = (Node *) n;",
    "VacuumStmt *n = makeNode(VacuumStmt);\n\n\t\t\t\t\tn->options = $3;\n\t\t\t\t\tn->rels = $5;\n\t\t\t\t\tn->is_vacuumcmd = false;\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make1($1);","$$ = lappend($1, $3);","","","$$ = makeDefElem($1, $2, @1);","$$ = $1;","$$ = \"analyze\";",
    "$$ = \"format\";","$$ = (Node *) makeString($1);","$$ = (Node *) $1;","$$ = NULL;","$$ = true;","$$ = false;","$$ = true;","$$ = false;",
    "$$ = true;","$$ = false;","$$ = true;","$$ = false;","$$ = $2;","$$ = NIL;","$$ = (Node *) makeVacuumRelation($1, InvalidOid, $2);","$$ = list_make1($1);",
    "$$ = lappend($1, $3);","$$ = $1;","$$ = NIL;","ExplainStmt *n = makeNode(ExplainStmt);\n\n\t\t\t\t\tn->query = $2;\n\t\t\t\t\tn->options = NIL;\n\t\t\t\t\t$$ = (Node *) n;","ExplainStmt *n = makeNode(ExplainStmt);\n\n\t\t\t\t\tn->query = $4;\n\t\t\t\t\tn->options = list_make1(makeDefElem(\"analyze\", NULL, @2));\n\t\t\t\t\tif ($3)\n\t\t\t\t\t\tn->options = lappend(n->options,\n\t\t\t\t\t\t\t\t\t\t\t makeDefElem(\"verbose\", NULL, @3));\n\t\t\t\t\t$$ = (Node *) n;","ExplainStmt *n = makeNode(ExplainStmt);\n\n\t\t\t\t\tn->query = $3;\n\t\t\t\t\tn->options = list_make1(makeDefElem(\"verbose\", NULL, @2));\n\t\t\t\t\t$$ = (Node *) n;","ExplainStmt *n = makeNode(ExplainStmt);\n\n\t\t\t\t\tn->query = $5;\n\t\t\t\t\tn->options = $3;\n\t\t\t\t\t$$ = (Node *) n;","",
    "","","","","","","","",
    "","PrepareStmt *n = makeNode(PrepareStmt);\n\n\t\t\t\t\tn->name = $2;\n\t\t\t\t\tn->argtypes = $3;\n\t\t\t\t\tn->query = $5;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = NIL;","","","","",
    "","ExecuteStmt *n = makeNode(ExecuteStmt);\n\n\t\t\t\t\tn->name = $2;\n\t\t\t\t\tn->params = $3;\n\t\t\t\t\t$$ = (Node *) n;","CreateTableAsStmt *ctas = makeNode(CreateTableAsStmt);\n\t\t\t\t\tExecuteStmt *n = makeNode(ExecuteStmt);\n\n\t\t\t\t\tn->name = $7;\n\t\t\t\t\tn->params = $8;\n\t\t\t\t\tctas->query = (Node *) n;\n\t\t\t\t\tctas->into = $4;\n\t\t\t\t\tctas->objtype = OBJECT_TABLE;\n\t\t\t\t\tctas->is_select_into = false;\n\t\t\t\t\tctas->if_not_exists = false;\n\t\t\t\t\t/* cram additional flags into the IntoClause */\n\t\t\t\t\t$4->rel->relpersistence = $2;\n\t\t\t\t\t$4->skipData = !($9);\n\t\t\t\t\t$$ = (Node *) ctas;","CreateTableAsStmt *ctas = makeNode(CreateTableAsStmt);\n\t\t\t\t\tExecuteStmt *n = makeNode(ExecuteStmt);\n\n\t\t\t\t\tn->name = $10;\n\t\t\t\t\tn->params = $11;\n\t\t\t\t\tctas->query = (Node *) n;\n\t\t\t\t\tctas->into = $7;\n\t\t\t\t\tctas->objtype = OBJECT_TABLE;\n\t\t\t\t\tctas->is_select_into = false;\n\t\t\t\t\tctas->if_not_exists = true;\n\t\t\t\t\t/* cram additional flags into the IntoClause */\n\t\t\t\t\t$7->rel->relpersistence = $2;\n\t\t\t\t\t$7->skipData = !($12);\n\t\t\t\t\t$$ = (Node *) ctas;","$$ = $2;","$$ = NIL;","DeallocateStmt *n = makeNode(DeallocateStmt);\n\n\t\t\t\t\t\tn->name = $2;\n\t\t\t\t\t\t$$ = (Node *) n;","DeallocateStmt *n = makeNode(DeallocateStmt);\n\n\t\t\t\t\t\tn->name = $3;\n\t\t\t\t\t\t$$ = (Node *) n;",
    "DeallocateStmt *n = makeNode(DeallocateStmt);\n\n\t\t\t\t\t\tn->name = NULL;\n\t\t\t\t\t\t$$ = (Node *) n;","DeallocateStmt *n = makeNode(DeallocateStmt);\n\n\t\t\t\t\t\tn->name = NULL;\n\t\t\t\t\t\t$$ = (Node *) n;","$5->relation = $4;\n\t\t\t\t\t$5->onConflictClause = $6;\n\t\t\t\t\t$5->returningList = $7;\n\t\t\t\t\t$5->withClause = $1;\n\t\t\t\t\t$$ = (Node *) $5;","$$ = $1;","$1->alias = makeAlias($3, NIL);\n\t\t\t\t\t$$ = $1;","$$ = makeNode(InsertStmt);\n\t\t\t\t\t$$->cols = NIL;\n\t\t\t\t\t$$->selectStmt = $1;","$$ = makeNode(InsertStmt);\n\t\t\t\t\t$$->cols = NIL;\n\t\t\t\t\t$$->override = $2;\n\t\t\t\t\t$$->selectStmt = $4;","$$ = makeNode(InsertStmt);\n\t\t\t\t\t$$->cols = $2;\n\t\t\t\t\t$$->selectStmt = $4;",
    "$$ = makeNode(InsertStmt);\n\t\t\t\t\t$$->cols = $2;\n\t\t\t\t\t$$->override = $5;\n\t\t\t\t\t$$->selectStmt = $7;","$$ = makeNode(InsertStmt);\n\t\t\t\t\t$$->cols = NIL;\n\t\t\t\t\t$$->selectStmt = NULL;","$$ = OVERRIDING_USER_VALUE;","$$ = OVERRIDING_SYSTEM_VALUE;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeNode(ResTarget);\n\t\t\t\t\t$$->name = $1;\n\t\t\t\t\t$$->indirection = check_indirection($2, yyscanner);\n\t\t\t\t\t$$->val = NULL;\n\t\t\t\t\t$$->location = @1;","$$ = makeNode(OnConflictClause);\n\t\t\t\t\t$$->action = ONCONFLICT_UPDATE;\n\t\t\t\t\t$$->infer = $3;\n\t\t\t\t\t$$->targetList = $7;\n\t\t\t\t\t$$->whereClause = $8;\n\t\t\t\t\t$$->location = @1;",
    "$$ = makeNode(OnConflictClause);\n\t\t\t\t\t$$->action = ONCONFLICT_NOTHING;\n\t\t\t\t\t$$->infer = $3;\n\t\t\t\t\t$$->targetList = NIL;\n\t\t\t\t\t$$->whereClause = NULL;\n\t\t\t\t\t$$->location = @1;","$$ = NULL;","$$ = makeNode(InferClause);\n\t\t\t\t\t$$->indexElems = $2;\n\t\t\t\t\t$$->whereClause = $4;\n\t\t\t\t\t$$->conname = NULL;\n\t\t\t\t\t$$->location = @1;","$$ = makeNode(InferClause);\n\t\t\t\t\t$$->indexElems = NIL;\n\t\t\t\t\t$$->whereClause = NULL;\n\t\t\t\t\t$$->conname = $3;\n\t\t\t\t\t$$->location = @1;","$$ = NULL;","$$ = $2;","$$ = NIL;","DeleteStmt *n = makeNode(DeleteStmt);\n\n\t\t\t\t\tn->relation = $4;\n\t\t\t\t\tn->usingClause = $5;\n\t\t\t\t\tn->whereClause = $6;\n\t\t\t\t\tn->returningList = $7;\n\t\t\t\t\tn->withClause = $1;\n\t\t\t\t\t$$ = (Node *) n;",
    "$$ = $2;","$$ = NIL;","LockStmt   *n = makeNode(LockStmt);\n\n\t\t\t\t\tn->relations = $3;\n\t\t\t\t\tn->mode = $4;\n\t\t\t\t\tn->nowait = $5;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = AccessExclusiveLock;","$$ = AccessShareLock;","$$ = RowShareLock;","$$ = RowExclusiveLock;",
    "$$ = ShareUpdateExclusiveLock;","$$ = ShareLock;","$$ = ShareRowExclusiveLock;","$$ = ExclusiveLock;","$$ = AccessExclusiveLock;","$$ = true;","$$ = false;","$$ = LockWaitError;",
    "$$ = LockWaitSkip;","$$ = LockWaitBlock;","UpdateStmt *n = makeNode(UpdateStmt);\n\n\t\t\t\t\tn->relation = $3;\n\t\t\t\t\tn->targetList = $5;\n\t\t\t\t\tn->fromClause = $6;\n\t\t\t\t\tn->whereClause = $7;\n\t\t\t\t\tn->returningList = $8;\n\t\t\t\t\tn->withClause = $1;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1;","$$ = list_concat($1,$3);","$1->val = (Node *) $3;\n\t\t\t\t\t$$ = list_make1($1);","int\t\t\tncolumns = list_length($2);\n\t\t\t\t\tint\t\t\ti = 1;\n\t\t\t\t\tListCell   *col_cell;\n\n\t\t\t\t\t/* Create a MultiAssignRef source for each target */\n\t\t\t\t\tforeach(col_cell, $2)\n\t\t\t\t\t{\n\t\t\t\t\t\tResTarget  *res_col = (ResTarget *) lfirst(col_cell);\n\t\t\t\t\t\tMultiAssignRef *r = makeNode(MultiAssignRef);\n\n\t\t\t\t\t\tr->source = (Node *) $5;\n\t\t\t\t\t\tr->colno = i;\n\t\t\t\t\t\tr->ncolumns = ncolumns;\n\t\t\t\t\t\tres_col->val = (Node *) r;\n\t\t\t\t\t\ti++;\n\t\t\t\t\t}\n\n\t\t\t\t\t$$ = $2;","$$ = makeNode(ResTarget);\n\t\t\t\t\t$$->name = $1;\n\t\t\t\t\t$$->indirection = check_indirection($2, yyscanner);\n\t\t\t\t\t$$->val = NULL;\t/* upper production sets this */\n\t\t\t\t\t$$->location = @1;",
    "$$ = list_make1($1);","$$ = lappend($1,$3);","MergeStmt  *m = makeNode(MergeStmt);\n\n\t\t\t\t\tm->withClause = $1;\n\t\t\t\t\tm->relation = $4;\n\t\t\t\t\tm->sourceRelation = $6;\n\t\t\t\t\tm->joinCondition = $8;\n\t\t\t\t\tm->mergeWhenClauses = $9;\n\n\t\t\t\t\t$$ = (Node *) m;","$$ = list_make1($1);","$$ = lappend($1,$2);","$5->matched = true;\n\t\t\t\t\t$5->condition = $3;\n\n\t\t\t\t\t$$ = (Node *) $5;","$5->matched = true;\n\t\t\t\t\t$5->condition = $3;\n\n\t\t\t\t\t$$ = (Node *) $5;","$6->matched = false;\n\t\t\t\t\t$6->condition = $4;\n\n\t\t\t\t\t$$ = (Node *) $6;",
    "MergeWhenClause *m = makeNode(MergeWhenClause);\n\n\t\t\t\t\tm->matched = true;\n\t\t\t\t\tm->commandType = CMD_NOTHING;\n\t\t\t\t\tm->condition = $3;\n\n\t\t\t\t\t$$ = (Node *) m;","MergeWhenClause *m = makeNode(MergeWhenClause);\n\n\t\t\t\t\tm->matched = false;\n\t\t\t\t\tm->commandType = CMD_NOTHING;\n\t\t\t\t\tm->condition = $4;\n\n\t\t\t\t\t$$ = (Node *) m;","$$ = $2;","$$ = NULL;","MergeWhenClause *n = makeNode(MergeWhenClause);\n\t\t\t\t\tn->commandType = CMD_UPDATE;\n\t\t\t\t\tn->override = OVERRIDING_NOT_SET;\n\t\t\t\t\tn->targetList = $3;\n\t\t\t\t\tn->values = NIL;\n\n\t\t\t\t\t$$ = n;","MergeWhenClause *n = makeNode(MergeWhenClause);\n\t\t\t\t\tn->commandType = CMD_DELETE;\n\t\t\t\t\tn->override = OVERRIDING_NOT_SET;\n\t\t\t\t\tn->targetList = NIL;\n\t\t\t\t\tn->values = NIL;\n\n\t\t\t\t\t$$ = n;","MergeWhenClause *n = makeNode(MergeWhenClause);\n\t\t\t\t\tn->commandType = CMD_INSERT;\n\t\t\t\t\tn->override = OVERRIDING_NOT_SET;\n\t\t\t\t\tn->targetList = NIL;\n\t\t\t\t\tn->values = $2;\n\t\t\t\t\t$$ = n;","MergeWhenClause *n = makeNode(MergeWhenClause);\n\t\t\t\t\tn->commandType = CMD_INSERT;\n\t\t\t\t\tn->override = $3;\n\t\t\t\t\tn->targetList = NIL;\n\t\t\t\t\tn->values = $5;\n\t\t\t\t\t$$ = n;",
    "MergeWhenClause *n = makeNode(MergeWhenClause);\n\t\t\t\t\tn->commandType = CMD_INSERT;\n\t\t\t\t\tn->override = OVERRIDING_NOT_SET;\n\t\t\t\t\tn->targetList = $3;\n\t\t\t\t\tn->values = $5;\n\t\t\t\t\t$$ = n;","MergeWhenClause *n = makeNode(MergeWhenClause);\n\t\t\t\t\tn->commandType = CMD_INSERT;\n\t\t\t\t\tn->override = $6;\n\t\t\t\t\tn->targetList = $3;\n\t\t\t\t\tn->values = $8;\n\t\t\t\t\t$$ = n;","MergeWhenClause *n = makeNode(MergeWhenClause);\n\t\t\t\t\tn->commandType = CMD_INSERT;\n\t\t\t\t\tn->override = OVERRIDING_NOT_SET;\n\t\t\t\t\tn->targetList = NIL;\n\t\t\t\t\tn->values = NIL;\n\t\t\t\t\t$$ = n;","$$ = $3;","DeclareCursorStmt *n = makeNode(DeclareCursorStmt);\n\n\t\t\t\t\tn->portalname = $2;\n\t\t\t\t\t/* currently we always set FAST_PLAN option */\n\t\t\t\t\tn->options = $3 | $5 | CURSOR_OPT_FAST_PLAN;\n\t\t\t\t\tn->query = $7;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1;","$$ = 0;","$$ = $1 | CURSOR_OPT_NO_SCROLL;",
    "$$ = $1 | CURSOR_OPT_SCROLL;","$$ = $1 | CURSOR_OPT_BINARY;","$$ = $1 | CURSOR_OPT_ASENSITIVE;","$$ = $1 | CURSOR_OPT_INSENSITIVE;","$$ = 0;","$$ = CURSOR_OPT_HOLD;","$$ = 0;","",
    "","$$ = $2;","$$ = $2;","$$ = $1;","insertSelectOptions((SelectStmt *) $1, $2, NIL,\n\t\t\t\t\t\t\t\t\t\tNULL, NULL,\n\t\t\t\t\t\t\t\t\t\tyyscanner);\n\t\t\t\t\t$$ = $1;","insertSelectOptions((SelectStmt *) $1, $2, $3,\n\t\t\t\t\t\t\t\t\t\t$4,\n\t\t\t\t\t\t\t\t\t\tNULL,\n\t\t\t\t\t\t\t\t\t\tyyscanner);\n\t\t\t\t\t$$ = $1;","insertSelectOptions((SelectStmt *) $1, $2, $4,\n\t\t\t\t\t\t\t\t\t\t$3,\n\t\t\t\t\t\t\t\t\t\tNULL,\n\t\t\t\t\t\t\t\t\t\tyyscanner);\n\t\t\t\t\t$$ = $1;","insertSelectOptions((SelectStmt *) $2, NULL, NIL,\n\t\t\t\t\t\t\t\t\t\tNULL,\n\t\t\t\t\t\t\t\t\t\t$1,\n\t\t\t\t\t\t\t\t\t\tyyscanner);\n\t\t\t\t\t$$ = $2;",
    "insertSelectOptions((SelectStmt *) $2, $3, NIL,\n\t\t\t\t\t\t\t\t\t\tNULL,\n\t\t\t\t\t\t\t\t\t\t$1,\n\t\t\t\t\t\t\t\t\t\tyyscanner);\n\t\t\t\t\t$$ = $2;","insertSelectOptions((SelectStmt *) $2, $3, $4,\n\t\t\t\t\t\t\t\t\t\t$5,\n\t\t\t\t\t\t\t\t\t\t$1,\n\t\t\t\t\t\t\t\t\t\tyyscanner);\n\t\t\t\t\t$$ = $2;","insertSelectOptions((SelectStmt *) $2, $3, $5,\n\t\t\t\t\t\t\t\t\t\t$4,\n\t\t\t\t\t\t\t\t\t\t$1,\n\t\t\t\t\t\t\t\t\t\tyyscanner);\n\t\t\t\t\t$$ = $2;","$$ = $1;","$$ = $1;","SelectStmt *n = makeNode(SelectStmt);\n\n\t\t\t\t\tn->targetList = $3;\n\t\t\t\t\tn->intoClause = $4;\n\t\t\t\t\tn->fromClause = $5;\n\t\t\t\t\tn->whereClause = $6;\n\t\t\t\t\tn->groupClause = ($7)->list;\n\t\t\t\t\tn->groupDistinct = ($7)->distinct;\n\t\t\t\t\tn->havingClause = $8;\n\t\t\t\t\tn->windowClause = $9;\n\t\t\t\t\t$$ = (Node *) n;","SelectStmt *n = makeNode(SelectStmt);\n\n\t\t\t\t\tn->distinctClause = $2;\n\t\t\t\t\tn->targetList = $3;\n\t\t\t\t\tn->intoClause = $4;\n\t\t\t\t\tn->fromClause = $5;\n\t\t\t\t\tn->whereClause = $6;\n\t\t\t\t\tn->groupClause = ($7)->list;\n\t\t\t\t\tn->groupDistinct = ($7)->distinct;\n\t\t\t\t\tn->havingClause = $8;\n\t\t\t\t\tn->windowClause = $9;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $1;",
    "/* same as SELECT * FROM relation_expr */\n\t\t\t\t\tColumnRef  *cr = makeNode(ColumnRef);\n\t\t\t\t\tResTarget  *rt = makeNode(ResTarget);\n\t\t\t\t\tSelectStmt *n = makeNode(SelectStmt);\n\n\t\t\t\t\tcr->fields = list_make1(makeNode(A_Star));\n\t\t\t\t\tcr->location = -1;\n\n\t\t\t\t\trt->name = NULL;\n\t\t\t\t\trt->indirection = NIL;\n\t\t\t\t\trt->val = (Node *) cr;\n\t\t\t\t\trt->location = -1;\n\n\t\t\t\t\tn->targetList = list_make1(rt);\n\t\t\t\t\tn->fromClause = list_make1($2);\n\t\t\t\t\t$$ = (Node *) n;","$$ = makeSetOp(SETOP_UNION, $3 == SET_QUANTIFIER_ALL, $1, $4);","$$ = makeSetOp(SETOP_INTERSECT, $3 == SET_QUANTIFIER_ALL, $1, $4);","$$ = makeSetOp(SETOP_EXCEPT, $3 == SET_QUANTIFIER_ALL, $1, $4);","$$ = makeNode(WithClause);\n\t\t\t\t$$->ctes = $2;\n\t\t\t\t$$->recursive = false;\n\t\t\t\t$$->location = @1;","$$ = makeNode(WithClause);\n\t\t\t\t$$->ctes = $2;\n\t\t\t\t$$->recursive = false;\n\t\t\t\t$$->location = @1;","$$ = makeNode(WithClause);\n\t\t\t\t$$->ctes = $3;\n\t\t\t\t$$->recursive = true;\n\t\t\t\t$$->location = @1;","$$ = list_make1($1);",
    "$$ = lappend($1, $3);","CommonTableExpr *n = makeNode(CommonTableExpr);\n\n\t\t\t\tn->ctename = $1;\n\t\t\t\tn->aliascolnames = $2;\n\t\t\t\tn->ctematerialized = $4;\n\t\t\t\tn->ctequery = $6;\n\t\t\t\tn->search_clause = castNode(CTESearchClause, $8);\n\t\t\t\tn->cycle_clause = castNode(CTECycleClause, $9);\n\t\t\t\tn->location = @1;\n\t\t\t\t$$ = (Node *) n;","$$ = CTEMaterializeAlways;","$$ = CTEMaterializeNever;","$$ = CTEMaterializeDefault;","CTESearchClause *n = makeNode(CTESearchClause);\n\n\t\t\t\tn->search_col_list = $5;\n\t\t\t\tn->search_breadth_first = false;\n\t\t\t\tn->search_seq_column = $7;\n\t\t\t\tn->location = @1;\n\t\t\t\t$$ = (Node *) n;","CTESearchClause *n = makeNode(CTESearchClause);\n\n\t\t\t\tn->search_col_list = $5;\n\t\t\t\tn->search_breadth_first = true;\n\t\t\t\tn->search_seq_column = $7;\n\t\t\t\tn->location = @1;\n\t\t\t\t$$ = (Node *) n;","$$ = NULL;",
    "CTECycleClause *n = makeNode(CTECycleClause);\n\n\t\t\t\tn->cycle_col_list = $2;\n\t\t\t\tn->cycle_mark_column = $4;\n\t\t\t\tn->cycle_mark_value = $6;\n\t\t\t\tn->cycle_mark_default = $8;\n\t\t\t\tn->cycle_path_column = $10;\n\t\t\t\tn->location = @1;\n\t\t\t\t$$ = (Node *) n;","CTECycleClause *n = makeNode(CTECycleClause);\n\n\t\t\t\tn->cycle_col_list = $2;\n\t\t\t\tn->cycle_mark_column = $4;\n\t\t\t\tn->cycle_mark_value = makeBoolAConst(true, -1);\n\t\t\t\tn->cycle_mark_default = makeBoolAConst(false, -1);\n\t\t\t\tn->cycle_path_column = $6;\n\t\t\t\tn->location = @1;\n\t\t\t\t$$ = (Node *) n;","$$ = NULL;","$$ = $1;","$$ = NULL;","$$ = makeNode(IntoClause);\n\t\t\t\t\t$$->rel = $2;\n\t\t\t\t\t$$->colNames = NIL;\n\t\t\t\t\t$$->options = NIL;\n\t\t\t\t\t$$->onCommit = ONCOMMIT_NOOP;\n\t\t\t\t\t$$->tableSpaceName = NULL;\n\t\t\t\t\t$$->viewQuery = NULL;\n\t\t\t\t\t$$->skipData = false;","$$ = NULL;","$$ = $3;\n\t\t\t\t\t$$->relpersistence = RELPERSISTENCE_TEMP;",
    "$$ = $3;\n\t\t\t\t\t$$->relpersistence = RELPERSISTENCE_TEMP;","$$ = $4;\n\t\t\t\t\t$$->relpersistence = RELPERSISTENCE_TEMP;","$$ = $4;\n\t\t\t\t\t$$->relpersistence = RELPERSISTENCE_TEMP;","ereport(WARNING,\n\t\t\t\t\t\t\t(errmsg(\"GLOBAL is deprecated in temporary table creation\"),\n\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t$$ = $4;\n\t\t\t\t\t$$->relpersistence = RELPERSISTENCE_TEMP;","ereport(WARNING,\n\t\t\t\t\t\t\t(errmsg(\"GLOBAL is deprecated in temporary table creation\"),\n\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t$$ = $4;\n\t\t\t\t\t$$->relpersistence = RELPERSISTENCE_TEMP;","$$ = $3;\n\t\t\t\t\t$$->relpersistence = RELPERSISTENCE_UNLOGGED;","$$ = $2;\n\t\t\t\t\t$$->relpersistence = RELPERSISTENCE_PERMANENT;","$$ = $1;\n\t\t\t\t\t$$->relpersistence = RELPERSISTENCE_PERMANENT;",
    "","","$$ = SET_QUANTIFIER_ALL;","$$ = SET_QUANTIFIER_DISTINCT;","$$ = SET_QUANTIFIER_DEFAULT;","$$ = list_make1(NIL);","$$ = $4;","",
    "","$$ = $1;","$$ = NIL;","$$ = $1;","$$ = NIL;","$$ = $3;","$$ = list_make1($1);","$$ = lappend($1, $3);",
    "$$ = makeNode(SortBy);\n\t\t\t\t\t$$->node = $1;\n\t\t\t\t\t$$->sortby_dir = SORTBY_USING;\n\t\t\t\t\t$$->sortby_nulls = $4;\n\t\t\t\t\t$$->useOp = $3;\n\t\t\t\t\t$$->location = @3;","$$ = makeNode(SortBy);\n\t\t\t\t\t$$->node = $1;\n\t\t\t\t\t$$->sortby_dir = $2;\n\t\t\t\t\t$$->sortby_nulls = $3;\n\t\t\t\t\t$$->useOp = NIL;\n\t\t\t\t\t$$->location = -1;\t\t/* no operator */","$$ = $1;\n\t\t\t\t\t($$)->limitOffset = $2;","$$ = $2;\n\t\t\t\t\t($$)->limitOffset = $1;","$$ = $1;","SelectLimit *n = (SelectLimit *) palloc(sizeof(SelectLimit));\n\n\t\t\t\t\tn->limitOffset = $1;\n\t\t\t\t\tn->limitCount = NULL;\n\t\t\t\t\tn->limitOption = LIMIT_OPTION_COUNT;\n\t\t\t\t\t$$ = n;","$$ = $1;","$$ = NULL;",
    "SelectLimit *n = (SelectLimit *) palloc(sizeof(SelectLimit));\n\n\t\t\t\t\tn->limitOffset = NULL;\n\t\t\t\t\tn->limitCount = $2;\n\t\t\t\t\tn->limitOption = LIMIT_OPTION_COUNT;\n\t\t\t\t\t$$ = n;","/* Disabled because it was too confusing, bjm 2002-02-18 */\n\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t errmsg(\"LIMIT #,# syntax is not supported\"),\n\t\t\t\t\t\t\t errhint(\"Use separate LIMIT and OFFSET clauses.\"),\n\t\t\t\t\t\t\t parser_errposition(@1)));","SelectLimit *n = (SelectLimit *) palloc(sizeof(SelectLimit));\n\n\t\t\t\t\tn->limitOffset = NULL;\n\t\t\t\t\tn->limitCount = $3;\n\t\t\t\t\tn->limitOption = LIMIT_OPTION_COUNT;\n\t\t\t\t\t$$ = n;","SelectLimit *n = (SelectLimit *) palloc(sizeof(SelectLimit));\n\n\t\t\t\t\tn->limitOffset = NULL;\n\t\t\t\t\tn->limitCount = $3;\n\t\t\t\t\tn->limitOption = LIMIT_OPTION_WITH_TIES;\n\t\t\t\t\t$$ = n;","SelectLimit *n = (SelectLimit *) palloc(sizeof(SelectLimit));\n\n\t\t\t\t\tn->limitOffset = NULL;\n\t\t\t\t\tn->limitCount = makeIntConst(1, -1);\n\t\t\t\t\tn->limitOption = LIMIT_OPTION_COUNT;\n\t\t\t\t\t$$ = n;","SelectLimit *n = (SelectLimit *) palloc(sizeof(SelectLimit));\n\n\t\t\t\t\tn->limitOffset = NULL;\n\t\t\t\t\tn->limitCount = makeIntConst(1, -1);\n\t\t\t\t\tn->limitOption = LIMIT_OPTION_WITH_TIES;\n\t\t\t\t\t$$ = n;","$$ = $2;","$$ = $2;",
    "$$ = $1;","/* LIMIT ALL is represented as a NULL constant */\n\t\t\t\t\t$$ = makeNullAConst(@1);","$$ = $1;","$$ = $1;","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"+\", NULL, $2, @1);","$$ = doNegate($2, @1);","$$ = makeIntConst($1,@1);","$$ = makeFloatConst($1,@1);",
    "$$ = 0;","$$ = 0;","$$ = 0;","$$ = 0;","GroupClause *n = (GroupClause *) palloc(sizeof(GroupClause));\n\n\t\t\t\t\tn->distinct = $3 == SET_QUANTIFIER_DISTINCT;\n\t\t\t\t\tn->list = $4;\n\t\t\t\t\t$$ = n;","GroupClause *n = (GroupClause *) palloc(sizeof(GroupClause));\n\n\t\t\t\t\tn->distinct = false;\n\t\t\t\t\tn->list = NIL;\n\t\t\t\t\t$$ = n;","$$ = list_make1($1);","$$ = lappend($1,$3);",
    "$$ = $1;","$$ = $1;","$$ = $1;","$$ = $1;","$$ = $1;","$$ = (Node *) makeGroupingSet(GROUPING_SET_EMPTY, NIL, @1);","$$ = (Node *) makeGroupingSet(GROUPING_SET_ROLLUP, $3, @1);","$$ = (Node *) makeGroupingSet(GROUPING_SET_CUBE, $3, @1);",
    "$$ = (Node *) makeGroupingSet(GROUPING_SET_SETS, $4, @1);","$$ = $2;","$$ = NULL;","$$ = $1;","$$ = NIL;","$$ = $1;","$$ = NIL;","$$ = list_make1($1);",
    "$$ = lappend($1, $2);","LockingClause *n = makeNode(LockingClause);\n\n\t\t\t\t\tn->lockedRels = $2;\n\t\t\t\t\tn->strength = $1;\n\t\t\t\t\tn->waitPolicy = $3;\n\t\t\t\t\t$$ = (Node *) n;","$$ = LCS_FORUPDATE;","$$ = LCS_FORNOKEYUPDATE;","$$ = LCS_FORSHARE;","$$ = LCS_FORKEYSHARE;","$$ = $2;","$$ = NIL;",
    "SelectStmt *n = makeNode(SelectStmt);\n\n\t\t\t\t\tn->valuesLists = list_make1($3);\n\t\t\t\t\t$$ = (Node *) n;","SelectStmt *n = (SelectStmt *) $1;\n\n\t\t\t\t\tn->valuesLists = lappend(n->valuesLists, $4);\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $3);","$1->alias = $2;\n\t\t\t\t\t$$ = (Node *) $1;","RangeTableSample *n = (RangeTableSample *) $3;\n\n\t\t\t\t\t$1->alias = $2;\n\t\t\t\t\t/* relation_expr goes inside the RangeTableSample node */\n\t\t\t\t\tn->relation = (Node *) $1;\n\t\t\t\t\t$$ = (Node *) n;",
    "RangeFunction *n = (RangeFunction *) $1;\n\n\t\t\t\t\tn->alias = linitial($2);\n\t\t\t\t\tn->coldeflist = lsecond($2);\n\t\t\t\t\t$$ = (Node *) n;","RangeFunction *n = (RangeFunction *) $2;\n\n\t\t\t\t\tn->lateral = true;\n\t\t\t\t\tn->alias = linitial($3);\n\t\t\t\t\tn->coldeflist = lsecond($3);\n\t\t\t\t\t$$ = (Node *) n;","RangeTableFunc *n = (RangeTableFunc *) $1;\n\n\t\t\t\t\tn->alias = $2;\n\t\t\t\t\t$$ = (Node *) n;","RangeTableFunc *n = (RangeTableFunc *) $2;\n\n\t\t\t\t\tn->lateral = true;\n\t\t\t\t\tn->alias = $3;\n\t\t\t\t\t$$ = (Node *) n;","RangeSubselect *n = makeNode(RangeSubselect);\n\n\t\t\t\t\tn->lateral = false;\n\t\t\t\t\tn->subquery = $1;\n\t\t\t\t\tn->alias = $2;\n\t\t\t\t\t$$ = (Node *) n;","RangeSubselect *n = makeNode(RangeSubselect);\n\n\t\t\t\t\tn->lateral = true;\n\t\t\t\t\tn->subquery = $2;\n\t\t\t\t\tn->alias = $3;\n\t\t\t\t\t$$ = (Node *) n;","$$ = (Node *) $1;","$2->alias = $4;\n\t\t\t\t\t$$ = (Node *) $2;",
    "$$ = $2;","/* CROSS JOIN is same as unqualified inner join */\n\t\t\t\t\tJoinExpr   *n = makeNode(JoinExpr);\n\n\t\t\t\t\tn->jointype = JOIN_INNER;\n\t\t\t\t\tn->isNatural = false;\n\t\t\t\t\tn->larg = $1;\n\t\t\t\t\tn->rarg = $4;\n\t\t\t\t\tn->usingClause = NIL;\n\t\t\t\t\tn->join_using_alias = NULL;\n\t\t\t\t\tn->quals = NULL;\n\t\t\t\t\t$$ = n;","JoinExpr   *n = makeNode(JoinExpr);\n\n\t\t\t\t\tn->jointype = $2;\n\t\t\t\t\tn->isNatural = false;\n\t\t\t\t\tn->larg = $1;\n\t\t\t\t\tn->rarg = $4;\n\t\t\t\t\tif ($5 != NULL && IsA($5, List))\n\t\t\t\t\t{\n\t\t\t\t\t\t /* USING clause */\n\t\t\t\t\t\tn->usingClause = linitial_node(List, castNode(List, $5));\n\t\t\t\t\t\tn->join_using_alias = lsecond_node(Alias, castNode(List, $5));\n\t\t\t\t\t}\n\t\t\t\t\telse\n\t\t\t\t\t{\n\t\t\t\t\t\t/* ON clause */\n\t\t\t\t\t\tn->quals = $5;\n\t\t\t\t\t}\n\t\t\t\t\t$$ = n;","/* letting join_type reduce to empty doesn't work */\n\t\t\t\t\tJoinExpr   *n = makeNode(JoinExpr);\n\n\t\t\t\t\tn->jointype = JOIN_INNER;\n\t\t\t\t\tn->isNatural = false;\n\t\t\t\t\tn->larg = $1;\n\t\t\t\t\tn->rarg = $3;\n\t\t\t\t\tif ($4 != NULL && IsA($4, List))\n\t\t\t\t\t{\n\t\t\t\t\t\t/* USING clause */\n\t\t\t\t\t\tn->usingClause = linitial_node(List, castNode(List, $4));\n\t\t\t\t\t\tn->join_using_alias = lsecond_node(Alias, castNode(List, $4));\n\t\t\t\t\t}\n\t\t\t\t\telse\n\t\t\t\t\t{\n\t\t\t\t\t\t/* ON clause */\n\t\t\t\t\t\tn->quals = $4;\n\t\t\t\t\t}\n\t\t\t\t\t$$ = n;","JoinExpr   *n = makeNode(JoinExpr);\n\n\t\t\t\t\tn->jointype = $3;\n\t\t\t\t\tn->isNatural = true;\n\t\t\t\t\tn->larg = $1;\n\t\t\t\t\tn->rarg = $5;\n\t\t\t\t\tn->usingClause = NIL; /* figure out which columns later... */\n\t\t\t\t\tn->join_using_alias = NULL;\n\t\t\t\t\tn->quals = NULL; /* fill later */\n\t\t\t\t\t$$ = n;","/* letting join_type reduce to empty doesn't work */\n\t\t\t\t\tJoinExpr   *n = makeNode(JoinExpr);\n\n\t\t\t\t\tn->jointype = JOIN_INNER;\n\t\t\t\t\tn->isNatural = true;\n\t\t\t\t\tn->larg = $1;\n\t\t\t\t\tn->rarg = $4;\n\t\t\t\t\tn->usingClause = NIL; /* figure out which columns later... */\n\t\t\t\t\tn->join_using_alias = NULL;\n\t\t\t\t\tn->quals = NULL; /* fill later */\n\t\t\t\t\t$$ = n;","$$ = makeNode(Alias);\n\t\t\t\t\t$$->aliasname = $2;\n\t\t\t\t\t$$->colnames = $4;","$$ = makeNode(Alias);\n\t\t\t\t\t$$->aliasname = $2;",
    "$$ = makeNode(Alias);\n\t\t\t\t\t$$->aliasname = $1;\n\t\t\t\t\t$$->colnames = $3;","$$ = makeNode(Alias);\n\t\t\t\t\t$$->aliasname = $1;","$$ = $1;","$$ = NULL;","$$ = makeNode(Alias);\n\t\t\t\t\t$$->aliasname = $2;\n\t\t\t\t\t/* the column name list will be inserted later */","$$ = NULL;","$$ = list_make2($1, NIL);","$$ = list_make2(NULL, $3);",
    "Alias\t   *a = makeNode(Alias);\n\n\t\t\t\t\ta->aliasname = $2;\n\t\t\t\t\t$$ = list_make2(a, $4);","Alias\t   *a = makeNode(Alias);\n\n\t\t\t\t\ta->aliasname = $1;\n\t\t\t\t\t$$ = list_make2(a, $3);","$$ = list_make2(NULL, NIL);","$$ = JOIN_FULL;","$$ = JOIN_LEFT;","$$ = JOIN_RIGHT;","$$ = JOIN_INNER;","",
    "","$$ = (Node *) list_make2($3, $5);","$$ = $2;","/* inheritance query, implicitly */\n\t\t\t\t\t$$ = $1;\n\t\t\t\t\t$$->inh = true;\n\t\t\t\t\t$$->alias = NULL;","$$ = $1;","/* inheritance query, explicitly */\n\t\t\t\t\t$$ = $1;\n\t\t\t\t\t$$->inh = true;\n\t\t\t\t\t$$->alias = NULL;","/* no inheritance */\n\t\t\t\t\t$$ = $2;\n\t\t\t\t\t$$->inh = false;\n\t\t\t\t\t$$->alias = NULL;","/* no inheritance, SQL99-style syntax */\n\t\t\t\t\t$$ = $3;\n\t\t\t\t\t$$->inh = false;\n\t\t\t\t\t$$->alias = NULL;",
    "$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = $1;","Alias\t   *alias = makeNode(Alias);\n\n\t\t\t\t\talias->aliasname = $2;\n\t\t\t\t\t$1->alias = alias;\n\t\t\t\t\t$$ = $1;","Alias\t   *alias = makeNode(Alias);\n\n\t\t\t\t\talias->aliasname = $3;\n\t\t\t\t\t$1->alias = alias;\n\t\t\t\t\t$$ = $1;","RangeTableSample *n = makeNode(RangeTableSample);\n\n\t\t\t\t\t/* n->relation will be filled in later */\n\t\t\t\t\tn->method = $2;\n\t\t\t\t\tn->args = $4;\n\t\t\t\t\tn->repeatable = $6;\n\t\t\t\t\tn->location = @2;\n\t\t\t\t\t$$ = (Node *) n;","$$ = (Node *) $3;","$$ = NULL;",
    "RangeFunction *n = makeNode(RangeFunction);\n\n\t\t\t\t\tn->lateral = false;\n\t\t\t\t\tn->ordinality = $2;\n\t\t\t\t\tn->is_rowsfrom = false;\n\t\t\t\t\tn->functions = list_make1(list_make2($1, NIL));\n\t\t\t\t\t/* alias and coldeflist are set by table_ref production */\n\t\t\t\t\t$$ = (Node *) n;","RangeFunction *n = makeNode(RangeFunction);\n\n\t\t\t\t\tn->lateral = false;\n\t\t\t\t\tn->ordinality = $6;\n\t\t\t\t\tn->is_rowsfrom = true;\n\t\t\t\t\tn->functions = $4;\n\t\t\t\t\t/* alias and coldeflist are set by table_ref production */\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make2($1, $2);","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = $3;","$$ = NIL;","$$ = true;",
    "$$ = false;","$$ = $2;","$$ = NULL;","$$ = $2;","CurrentOfExpr *n = makeNode(CurrentOfExpr);\n\n\t\t\t\t\t/* cvarno is filled in by parse analysis */\n\t\t\t\t\tn->cursor_name = $4;\n\t\t\t\t\tn->cursor_param = 0;\n\t\t\t\t\t$$ = (Node *) n;","$$ = NULL;","$$ = $1;","$$ = NIL;",
    "$$ = list_make1($1);","$$ = lappend($1, $3);","ColumnDef *n = makeNode(ColumnDef);\n\n\t\t\t\t\tn->colname = $1;\n\t\t\t\t\tn->typeName = $2;\n\t\t\t\t\tn->inhcount = 0;\n\t\t\t\t\tn->is_local = true;\n\t\t\t\t\tn->is_not_null = false;\n\t\t\t\t\tn->is_from_type = false;\n\t\t\t\t\tn->storage = 0;\n\t\t\t\t\tn->raw_default = NULL;\n\t\t\t\t\tn->cooked_default = NULL;\n\t\t\t\t\tn->collClause = (CollateClause *) $3;\n\t\t\t\t\tn->collOid = InvalidOid;\n\t\t\t\t\tn->constraints = NIL;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","RangeTableFunc *n = makeNode(RangeTableFunc);\n\n\t\t\t\t\tn->rowexpr = $3;\n\t\t\t\t\tn->docexpr = $4;\n\t\t\t\t\tn->columns = $6;\n\t\t\t\t\tn->namespaces = NIL;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","RangeTableFunc *n = makeNode(RangeTableFunc);\n\n\t\t\t\t\tn->rowexpr = $8;\n\t\t\t\t\tn->docexpr = $9;\n\t\t\t\t\tn->columns = $11;\n\t\t\t\t\tn->namespaces = $5;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","$$ = list_make1($1);","$$ = lappend($1, $3);","RangeTableFuncCol *fc = makeNode(RangeTableFuncCol);\n\n\t\t\t\t\tfc->colname = $1;\n\t\t\t\t\tfc->for_ordinality = false;\n\t\t\t\t\tfc->typeName = $2;\n\t\t\t\t\tfc->is_not_null = false;\n\t\t\t\t\tfc->colexpr = NULL;\n\t\t\t\t\tfc->coldefexpr = NULL;\n\t\t\t\t\tfc->location = @1;\n\n\t\t\t\t\t$$ = (Node *) fc;",
    "RangeTableFuncCol *fc = makeNode(RangeTableFuncCol);\n\t\t\t\t\tListCell   *option;\n\t\t\t\t\tbool\t\tnullability_seen = false;\n\n\t\t\t\t\tfc->colname = $1;\n\t\t\t\t\tfc->typeName = $2;\n\t\t\t\t\tfc->for_ordinality = false;\n\t\t\t\t\tfc->is_not_null = false;\n\t\t\t\t\tfc->colexpr = NULL;\n\t\t\t\t\tfc->coldefexpr = NULL;\n\t\t\t\t\tfc->location = @1;\n\n\t\t\t\t\tforeach(option, $3)\n\t\t\t\t\t{\n\t\t\t\t\t\tDefElem   *defel = (DefElem *) lfirst(option);\n\n\t\t\t\t\t\tif (strcmp(defel->defname, \"default\") == 0)\n\t\t\t\t\t\t{\n\t\t\t\t\t\t\tif (fc->coldefexpr != NULL)\n\t\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t\t errmsg(\"only one DEFAULT value is allowed\"),\n\t\t\t\t\t\t\t\t\t\t parser_errposition(defel->location)));\n\t\t\t\t\t\t\tfc->coldefexpr = defel->arg;\n\t\t\t\t\t\t}\n\t\t\t\t\t\telse if (strcmp(defel->defname, \"path\") == 0)\n\t\t\t\t\t\t{\n\t\t\t\t\t\t\tif (fc->colexpr != NULL)\n\t\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t\t errmsg(\"only one PATH value per column is allowed\"),\n\t\t\t\t\t\t\t\t\t\t parser_errposition(defel->location)));\n\t\t\t\t\t\t\tfc->colexpr = defel->arg;\n\t\t\t\t\t\t}\n\t\t\t\t\t\telse if (strcmp(defel->defname, \"__pg__is_not_null\") == 0)\n\t\t\t\t\t\t{\n\t\t\t\t\t\t\tif (nullability_seen)\n\t\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t\t errmsg(\"conflicting or redundant NULL / NOT NULL declarations for column \\\"%s\\\"\", fc->colname),\n\t\t\t\t\t\t\t\t\t\t parser_errposition(defel->location)));\n\t\t\t\t\t\t\tfc->is_not_null = boolVal(defel->arg);\n\t\t\t\t\t\t\tnullability_seen = true;\n\t\t\t\t\t\t}\n\t\t\t\t\t\telse\n\t\t\t\t\t\t{\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t errmsg(\"unrecognized column option \\\"%s\\\"\",\n\t\t\t\t\t\t\t\t\t\t\tdefel->defname),\n\t\t\t\t\t\t\t\t\t parser_errposition(defel->location)));\n\t\t\t\t\t\t}\n\t\t\t\t\t}\n\t\t\t\t\t$$ = (Node *) fc;","RangeTableFuncCol *fc = makeNode(RangeTableFuncCol);\n\n\t\t\t\t\tfc->colname = $1;\n\t\t\t\t\tfc->for_ordinality = true;\n\t\t\t\t\t/* other fields are ignored, initialized by makeNode */\n\t\t\t\t\tfc->location = @1;\n\n\t\t\t\t\t$$ = (Node *) fc;","$$ = list_make1($1);","$$ = lappend($1, $2);","if (strcmp($1, \"__pg__is_not_null\") == 0)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"option name \\\"%s\\\" cannot be used in XMLTABLE\", $1),\n\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t$$ = makeDefElem($1, $2, @1);","$$ = makeDefElem(\"default\", $2, @1);","$$ = makeDefElem(\"__pg__is_not_null\", (Node *) makeBoolean(true), @1);","$$ = makeDefElem(\"__pg__is_not_null\", (Node *) makeBoolean(false), @1);",
    "$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeNode(ResTarget);\n\t\t\t\t\t$$->name = $3;\n\t\t\t\t\t$$->indirection = NIL;\n\t\t\t\t\t$$->val = $1;\n\t\t\t\t\t$$->location = @1;","$$ = makeNode(ResTarget);\n\t\t\t\t\t$$->name = NULL;\n\t\t\t\t\t$$->indirection = NIL;\n\t\t\t\t\t$$->val = $2;\n\t\t\t\t\t$$->location = @1;","$$ = $1;\n\t\t\t\t\t$$->arrayBounds = $2;","$$ = $2;\n\t\t\t\t\t$$->arrayBounds = $3;\n\t\t\t\t\t$$->setof = true;","$$ = $1;\n\t\t\t\t\t$$->arrayBounds = list_make1(makeInteger($4));","$$ = $2;\n\t\t\t\t\t$$->arrayBounds = list_make1(makeInteger($5));\n\t\t\t\t\t$$->setof = true;",
    "$$ = $1;\n\t\t\t\t\t$$->arrayBounds = list_make1(makeInteger(-1));","$$ = $2;\n\t\t\t\t\t$$->arrayBounds = list_make1(makeInteger(-1));\n\t\t\t\t\t$$->setof = true;","$$ = lappend($1, makeInteger(-1));","$$ = lappend($1, makeInteger($3));","$$ = NIL;","$$ = $1;","$$ = $1;","$$ = $1;",
    "$$ = $1;","$$ = $1;","$$ = $1;\n\t\t\t\t\t$$->typmods = $2;","$$ = $1;\n\t\t\t\t\t$$->typmods = list_make2(makeIntConst(INTERVAL_FULL_RANGE, -1),\n\t\t\t\t\t\t\t\t\t\t\t makeIntConst($3, @3));","$$ = $1;","$$ = $1;","$$ = $1;","$$ = $1;",
    "$$ = makeTypeName($1);\n\t\t\t\t\t$$->typmods = $2;\n\t\t\t\t\t$$->location = @1;","$$ = makeTypeNameFromNameList(lcons(makeString($1), $2));\n\t\t\t\t\t$$->typmods = $3;\n\t\t\t\t\t$$->location = @1;","$$ = $2;","$$ = NIL;","$$ = SystemTypeName(\"int4\");\n\t\t\t\t\t$$->location = @1;","$$ = SystemTypeName(\"int4\");\n\t\t\t\t\t$$->location = @1;","$$ = SystemTypeName(\"int2\");\n\t\t\t\t\t$$->location = @1;","$$ = SystemTypeName(\"int8\");\n\t\t\t\t\t$$->location = @1;",
    "$$ = SystemTypeName(\"float4\");\n\t\t\t\t\t$$->location = @1;","$$ = $2;\n\t\t\t\t\t$$->location = @1;","$$ = SystemTypeName(\"float8\");\n\t\t\t\t\t$$->location = @1;","$$ = SystemTypeName(\"numeric\");\n\t\t\t\t\t$$->typmods = $2;\n\t\t\t\t\t$$->location = @1;","$$ = SystemTypeName(\"numeric\");\n\t\t\t\t\t$$->typmods = $2;\n\t\t\t\t\t$$->location = @1;","$$ = SystemTypeName(\"numeric\");\n\t\t\t\t\t$$->typmods = $2;\n\t\t\t\t\t$$->location = @1;","$$ = SystemTypeName(\"bool\");\n\t\t\t\t\t$$->location = @1;","/*\n\t\t\t\t\t * Check FLOAT() precision limits assuming IEEE floating\n\t\t\t\t\t * types - thomas 1997-09-18\n\t\t\t\t\t */\n\t\t\t\t\tif ($2 < 1)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_INVALID_PARAMETER_VALUE),\n\t\t\t\t\t\t\t\t errmsg(\"precision for type float must be at least 1 bit\"),\n\t\t\t\t\t\t\t\t parser_errposition(@2)));\n\t\t\t\t\telse if ($2 <= 24)\n\t\t\t\t\t\t$$ = SystemTypeName(\"float4\");\n\t\t\t\t\telse if ($2 <= 53)\n\t\t\t\t\t\t$$ = SystemTypeName(\"float8\");\n\t\t\t\t\telse\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_INVALID_PARAMETER_VALUE),\n\t\t\t\t\t\t\t\t errmsg(\"precision for type float must be less than 54 bits\"),\n\t\t\t\t\t\t\t\t parser_errposition(@2)));",
    "$$ = SystemTypeName(\"float8\");","$$ = $1;","$$ = $1;","$$ = $1;","$$ = $1;\n\t\t\t\t\t$$->typmods = NIL;","char *typname;\n\n\t\t\t\t\ttypname = $2 ? \"varbit\" : \"bit\";\n\t\t\t\t\t$$ = SystemTypeName(typname);\n\t\t\t\t\t$$->typmods = $4;\n\t\t\t\t\t$$->location = @1;","/* bit defaults to bit(1), varbit to no limit */\n\t\t\t\t\tif ($2)\n\t\t\t\t\t{\n\t\t\t\t\t\t$$ = SystemTypeName(\"varbit\");\n\t\t\t\t\t}\n\t\t\t\t\telse\n\t\t\t\t\t{\n\t\t\t\t\t\t$$ = SystemTypeName(\"bit\");\n\t\t\t\t\t\t$$->typmods = list_make1(makeIntConst(1, -1));\n\t\t\t\t\t}\n\t\t\t\t\t$$->location = @1;","$$ = $1;",
    "$$ = $1;","$$ = $1;","/* Length was not specified so allow to be unrestricted.\n\t\t\t\t\t * This handles problems with fixed-length (bpchar) strings\n\t\t\t\t\t * which in column definitions must default to a length\n\t\t\t\t\t * of one, but should not be constrained if the length\n\t\t\t\t\t * was not specified.\n\t\t\t\t\t */\n\t\t\t\t\t$$ = $1;\n\t\t\t\t\t$$->typmods = NIL;","$$ = SystemTypeName($1);\n\t\t\t\t\t$$->typmods = list_make1(makeIntConst($3, @3));\n\t\t\t\t\t$$->location = @1;","$$ = SystemTypeName($1);\n\t\t\t\t\t/* char defaults to char(1), varchar to no limit */\n\t\t\t\t\tif (strcmp($1, \"bpchar\") == 0)\n\t\t\t\t\t\t$$->typmods = list_make1(makeIntConst(1, -1));\n\t\t\t\t\t$$->location = @1;","$$ = $2 ? \"varchar\": \"bpchar\";","$$ = $2 ? \"varchar\": \"bpchar\";","$$ = \"varchar\";",
    "$$ = $3 ? \"varchar\": \"bpchar\";","$$ = $3 ? \"varchar\": \"bpchar\";","$$ = $2 ? \"varchar\": \"bpchar\";","$$ = true;","$$ = false;","if ($5)\n\t\t\t\t\t\t$$ = SystemTypeName(\"timestamptz\");\n\t\t\t\t\telse\n\t\t\t\t\t\t$$ = SystemTypeName(\"timestamp\");\n\t\t\t\t\t$$->typmods = list_make1(makeIntConst($3, @3));\n\t\t\t\t\t$$->location = @1;","if ($2)\n\t\t\t\t\t\t$$ = SystemTypeName(\"timestamptz\");\n\t\t\t\t\telse\n\t\t\t\t\t\t$$ = SystemTypeName(\"timestamp\");\n\t\t\t\t\t$$->location = @1;","if ($5)\n\t\t\t\t\t\t$$ = SystemTypeName(\"timetz\");\n\t\t\t\t\telse\n\t\t\t\t\t\t$$ = SystemTypeName(\"time\");\n\t\t\t\t\t$$->typmods = list_make1(makeIntConst($3, @3));\n\t\t\t\t\t$$->location = @1;",
    "if ($2)\n\t\t\t\t\t\t$$ = SystemTypeName(\"timetz\");\n\t\t\t\t\telse\n\t\t\t\t\t\t$$ = SystemTypeName(\"time\");\n\t\t\t\t\t$$->location = @1;","$$ = SystemTypeName(\"interval\");\n\t\t\t\t\t$$->location = @1;","$$ = true;","$$ = false;","$$ = false;","$$ = list_make1(makeIntConst(INTERVAL_MASK(YEAR), @1));","$$ = list_make1(makeIntConst(INTERVAL_MASK(MONTH), @1));","$$ = list_make1(makeIntConst(INTERVAL_MASK(DAY), @1));",
    "$$ = list_make1(makeIntConst(INTERVAL_MASK(HOUR), @1));","$$ = list_make1(makeIntConst(INTERVAL_MASK(MINUTE), @1));","$$ = $1;","$$ = list_make1(makeIntConst(INTERVAL_MASK(YEAR) |\n\t\t\t\t\t\t\t\t\t\t\t\t INTERVAL_MASK(MONTH), @1));","$$ = list_make1(makeIntConst(INTERVAL_MASK(DAY) |\n\t\t\t\t\t\t\t\t\t\t\t\t INTERVAL_MASK(HOUR), @1));","$$ = list_make1(makeIntConst(INTERVAL_MASK(DAY) |\n\t\t\t\t\t\t\t\t\t\t\t\t INTERVAL_MASK(HOUR) |\n\t\t\t\t\t\t\t\t\t\t\t\t INTERVAL_MASK(MINUTE), @1));","$$ = $3;\n\t\t\t\t\tlinitial($$) = makeIntConst(INTERVAL_MASK(DAY) |\n\t\t\t\t\t\t\t\t\t\t\t\tINTERVAL_MASK(HOUR) |\n\t\t\t\t\t\t\t\t\t\t\t\tINTERVAL_MASK(MINUTE) |\n\t\t\t\t\t\t\t\t\t\t\t\tINTERVAL_MASK(SECOND), @1);","$$ = list_make1(makeIntConst(INTERVAL_MASK(HOUR) |\n\t\t\t\t\t\t\t\t\t\t\t\t INTERVAL_MASK(MINUTE), @1));",
    "$$ = $3;\n\t\t\t\t\tlinitial($$) = makeIntConst(INTERVAL_MASK(HOUR) |\n\t\t\t\t\t\t\t\t\t\t\t\tINTERVAL_MASK(MINUTE) |\n\t\t\t\t\t\t\t\t\t\t\t\tINTERVAL_MASK(SECOND), @1);","$$ = $3;\n\t\t\t\t\tlinitial($$) = makeIntConst(INTERVAL_MASK(MINUTE) |\n\t\t\t\t\t\t\t\t\t\t\t\tINTERVAL_MASK(SECOND), @1);","$$ = NIL;","$$ = list_make1(makeIntConst(INTERVAL_MASK(SECOND), @1));","$$ = list_make2(makeIntConst(INTERVAL_MASK(SECOND), @1),\n\t\t\t\t\t\t\t\t\tmakeIntConst($3, @3));","$$ = $1;","$$ = makeTypeCast($1, $3, @2);","CollateClause *n = makeNode(CollateClause);\n\n\t\t\t\t\tn->arg = $1;\n\t\t\t\t\tn->collname = $3;\n\t\t\t\t\tn->location = @2;\n\t\t\t\t\t$$ = (Node *) n;",
    "$$ = (Node *) makeFuncCall(SystemFuncName(\"timezone\"),\n\t\t\t\t\t\t\t\t\t\t\t   list_make2($5, $1),\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"+\", NULL, $2, @1);","$$ = doNegate($2, @1);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"+\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"-\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"*\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"/\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"%\", $1, $3, @2);",
    "$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"^\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"<\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \">\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"=\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"<=\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \">=\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"<>\", $1, $3, @2);","$$ = (Node *) makeA_Expr(AEXPR_OP, $2, $1, $3, @2);",
    "$$ = (Node *) makeA_Expr(AEXPR_OP, $1, NULL, $2, @1);","$$ = makeAndExpr($1, $3, @2);","$$ = makeOrExpr($1, $3, @2);","$$ = makeNotExpr($2, @1);","$$ = makeNotExpr($2, @1);","$$ = (Node *) makeSimpleA_Expr(AEXPR_LIKE, \"~~\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, $3, @2);","FuncCall   *n = makeFuncCall(SystemFuncName(\"like_escape\"),\n\t\t\t\t\t\t\t\t\t\t\t\t list_make2($3, $5),\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @2);\n\t\t\t\t\t$$ = (Node *) makeSimpleA_Expr(AEXPR_LIKE, \"~~\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, (Node *) n, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_LIKE, \"!~~\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, $4, @2);",
    "FuncCall   *n = makeFuncCall(SystemFuncName(\"like_escape\"),\n\t\t\t\t\t\t\t\t\t\t\t\t list_make2($4, $6),\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @2);\n\t\t\t\t\t$$ = (Node *) makeSimpleA_Expr(AEXPR_LIKE, \"!~~\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, (Node *) n, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_ILIKE, \"~~*\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, $3, @2);","FuncCall   *n = makeFuncCall(SystemFuncName(\"like_escape\"),\n\t\t\t\t\t\t\t\t\t\t\t\t list_make2($3, $5),\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @2);\n\t\t\t\t\t$$ = (Node *) makeSimpleA_Expr(AEXPR_ILIKE, \"~~*\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, (Node *) n, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_ILIKE, \"!~~*\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, $4, @2);","FuncCall   *n = makeFuncCall(SystemFuncName(\"like_escape\"),\n\t\t\t\t\t\t\t\t\t\t\t\t list_make2($4, $6),\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @2);\n\t\t\t\t\t$$ = (Node *) makeSimpleA_Expr(AEXPR_ILIKE, \"!~~*\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, (Node *) n, @2);","FuncCall   *n = makeFuncCall(SystemFuncName(\"similar_to_escape\"),\n\t\t\t\t\t\t\t\t\t\t\t\t list_make1($4),\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @2);\n\t\t\t\t\t$$ = (Node *) makeSimpleA_Expr(AEXPR_SIMILAR, \"~\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, (Node *) n, @2);","FuncCall   *n = makeFuncCall(SystemFuncName(\"similar_to_escape\"),\n\t\t\t\t\t\t\t\t\t\t\t\t list_make2($4, $6),\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @2);\n\t\t\t\t\t$$ = (Node *) makeSimpleA_Expr(AEXPR_SIMILAR, \"~\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, (Node *) n, @2);","FuncCall   *n = makeFuncCall(SystemFuncName(\"similar_to_escape\"),\n\t\t\t\t\t\t\t\t\t\t\t\t list_make1($5),\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @2);\n\t\t\t\t\t$$ = (Node *) makeSimpleA_Expr(AEXPR_SIMILAR, \"!~\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, (Node *) n, @2);",
    "FuncCall   *n = makeFuncCall(SystemFuncName(\"similar_to_escape\"),\n\t\t\t\t\t\t\t\t\t\t\t\t list_make2($5, $7),\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @2);\n\t\t\t\t\t$$ = (Node *) makeSimpleA_Expr(AEXPR_SIMILAR, \"!~\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1, (Node *) n, @2);","NullTest   *n = makeNode(NullTest);\n\n\t\t\t\t\tn->arg = (Expr *) $1;\n\t\t\t\t\tn->nulltesttype = IS_NULL;\n\t\t\t\t\tn->location = @2;\n\t\t\t\t\t$$ = (Node *) n;","NullTest   *n = makeNode(NullTest);\n\n\t\t\t\t\tn->arg = (Expr *) $1;\n\t\t\t\t\tn->nulltesttype = IS_NULL;\n\t\t\t\t\tn->location = @2;\n\t\t\t\t\t$$ = (Node *) n;","NullTest   *n = makeNode(NullTest);\n\n\t\t\t\t\tn->arg = (Expr *) $1;\n\t\t\t\t\tn->nulltesttype = IS_NOT_NULL;\n\t\t\t\t\tn->location = @2;\n\t\t\t\t\t$$ = (Node *) n;","NullTest   *n = makeNode(NullTest);\n\n\t\t\t\t\tn->arg = (Expr *) $1;\n\t\t\t\t\tn->nulltesttype = IS_NOT_NULL;\n\t\t\t\t\tn->location = @2;\n\t\t\t\t\t$$ = (Node *) n;","if (list_length($1) != 2)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"wrong number of parameters on left side of OVERLAPS expression\"),\n\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\tif (list_length($3) != 2)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"wrong number of parameters on right side of OVERLAPS expression\"),\n\t\t\t\t\t\t\t\t parser_errposition(@3)));\n\t\t\t\t\t$$ = (Node *) makeFuncCall(SystemFuncName(\"overlaps\"),\n\t\t\t\t\t\t\t\t\t\t\t   list_concat($1, $3),\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @2);","BooleanTest *b = makeNode(BooleanTest);\n\n\t\t\t\t\tb->arg = (Expr *) $1;\n\t\t\t\t\tb->booltesttype = IS_TRUE;\n\t\t\t\t\tb->location = @2;\n\t\t\t\t\t$$ = (Node *) b;","BooleanTest *b = makeNode(BooleanTest);\n\n\t\t\t\t\tb->arg = (Expr *) $1;\n\t\t\t\t\tb->booltesttype = IS_NOT_TRUE;\n\t\t\t\t\tb->location = @2;\n\t\t\t\t\t$$ = (Node *) b;",
    "BooleanTest *b = makeNode(BooleanTest);\n\n\t\t\t\t\tb->arg = (Expr *) $1;\n\t\t\t\t\tb->booltesttype = IS_FALSE;\n\t\t\t\t\tb->location = @2;\n\t\t\t\t\t$$ = (Node *) b;","BooleanTest *b = makeNode(BooleanTest);\n\n\t\t\t\t\tb->arg = (Expr *) $1;\n\t\t\t\t\tb->booltesttype = IS_NOT_FALSE;\n\t\t\t\t\tb->location = @2;\n\t\t\t\t\t$$ = (Node *) b;","BooleanTest *b = makeNode(BooleanTest);\n\n\t\t\t\t\tb->arg = (Expr *) $1;\n\t\t\t\t\tb->booltesttype = IS_UNKNOWN;\n\t\t\t\t\tb->location = @2;\n\t\t\t\t\t$$ = (Node *) b;","BooleanTest *b = makeNode(BooleanTest);\n\n\t\t\t\t\tb->arg = (Expr *) $1;\n\t\t\t\t\tb->booltesttype = IS_NOT_UNKNOWN;\n\t\t\t\t\tb->location = @2;\n\t\t\t\t\t$$ = (Node *) b;","$$ = (Node *) makeSimpleA_Expr(AEXPR_DISTINCT, \"=\", $1, $5, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_NOT_DISTINCT, \"=\", $1, $6, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_BETWEEN,\n\t\t\t\t\t\t\t\t\t\t\t\t   \"BETWEEN\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1,\n\t\t\t\t\t\t\t\t\t\t\t\t   (Node *) list_make2($4, $6),\n\t\t\t\t\t\t\t\t\t\t\t\t   @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_NOT_BETWEEN,\n\t\t\t\t\t\t\t\t\t\t\t\t   \"NOT BETWEEN\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1,\n\t\t\t\t\t\t\t\t\t\t\t\t   (Node *) list_make2($5, $7),\n\t\t\t\t\t\t\t\t\t\t\t\t   @2);",
    "$$ = (Node *) makeSimpleA_Expr(AEXPR_BETWEEN_SYM,\n\t\t\t\t\t\t\t\t\t\t\t\t   \"BETWEEN SYMMETRIC\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1,\n\t\t\t\t\t\t\t\t\t\t\t\t   (Node *) list_make2($4, $6),\n\t\t\t\t\t\t\t\t\t\t\t\t   @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_NOT_BETWEEN_SYM,\n\t\t\t\t\t\t\t\t\t\t\t\t   \"NOT BETWEEN SYMMETRIC\",\n\t\t\t\t\t\t\t\t\t\t\t\t   $1,\n\t\t\t\t\t\t\t\t\t\t\t\t   (Node *) list_make2($5, $7),\n\t\t\t\t\t\t\t\t\t\t\t\t   @2);","/* in_expr returns a SubLink or a list of a_exprs */\n\t\t\t\t\tif (IsA($3, SubLink))\n\t\t\t\t\t{\n\t\t\t\t\t\t/* generate foo = ANY (subquery) */\n\t\t\t\t\t\tSubLink\t   *n = (SubLink *) $3;\n\n\t\t\t\t\t\tn->subLinkType = ANY_SUBLINK;\n\t\t\t\t\t\tn->subLinkId = 0;\n\t\t\t\t\t\tn->testexpr = $1;\n\t\t\t\t\t\tn->operName = NIL;\t\t/* show it's IN not = ANY */\n\t\t\t\t\t\tn->location = @2;\n\t\t\t\t\t\t$$ = (Node *) n;\n\t\t\t\t\t}\n\t\t\t\t\telse\n\t\t\t\t\t{\n\t\t\t\t\t\t/* generate scalar IN expression */\n\t\t\t\t\t\t$$ = (Node *) makeSimpleA_Expr(AEXPR_IN, \"=\", $1, $3, @2);\n\t\t\t\t\t}","/* in_expr returns a SubLink or a list of a_exprs */\n\t\t\t\t\tif (IsA($4, SubLink))\n\t\t\t\t\t{\n\t\t\t\t\t\t/* generate NOT (foo = ANY (subquery)) */\n\t\t\t\t\t\t/* Make an = ANY node */\n\t\t\t\t\t\tSubLink\t   *n = (SubLink *) $4;\n\n\t\t\t\t\t\tn->subLinkType = ANY_SUBLINK;\n\t\t\t\t\t\tn->subLinkId = 0;\n\t\t\t\t\t\tn->testexpr = $1;\n\t\t\t\t\t\tn->operName = NIL;\t\t/* show it's IN not = ANY */\n\t\t\t\t\t\tn->location = @2;\n\t\t\t\t\t\t/* Stick a NOT on top; must have same parse location */\n\t\t\t\t\t\t$$ = makeNotExpr((Node *) n, @2);\n\t\t\t\t\t}\n\t\t\t\t\telse\n\t\t\t\t\t{\n\t\t\t\t\t\t/* generate scalar NOT IN expression */\n\t\t\t\t\t\t$$ = (Node *) makeSimpleA_Expr(AEXPR_IN, \"<>\", $1, $4, @2);\n\t\t\t\t\t}","SubLink\t   *n = makeNode(SubLink);\n\n\t\t\t\t\tn->subLinkType = $3;\n\t\t\t\t\tn->subLinkId = 0;\n\t\t\t\t\tn->testexpr = $1;\n\t\t\t\t\tn->operName = $2;\n\t\t\t\t\tn->subselect = $4;\n\t\t\t\t\tn->location = @2;\n\t\t\t\t\t$$ = (Node *) n;","if ($3 == ANY_SUBLINK)\n\t\t\t\t\t\t$$ = (Node *) makeA_Expr(AEXPR_OP_ANY, $2, $1, $5, @2);\n\t\t\t\t\telse\n\t\t\t\t\t\t$$ = (Node *) makeA_Expr(AEXPR_OP_ALL, $2, $1, $5, @2);","/* Not sure how to get rid of the parentheses\n\t\t\t\t\t * but there are lots of shift/reduce errors without them.\n\t\t\t\t\t *\n\t\t\t\t\t * Should be able to implement this by plopping the entire\n\t\t\t\t\t * select into a node, then transforming the target expressions\n\t\t\t\t\t * from whatever they are into count(*), and testing the\n\t\t\t\t\t * entire result equal to one.\n\t\t\t\t\t * But, will probably implement a separate node in the executor.\n\t\t\t\t\t */\n\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t(errcode(ERRCODE_FEATURE_NOT_SUPPORTED),\n\t\t\t\t\t\t\t errmsg(\"UNIQUE predicate is not yet implemented\"),\n\t\t\t\t\t\t\t parser_errposition(@1)));","$$ = makeXmlExpr(IS_DOCUMENT, NULL, NIL,\n\t\t\t\t\t\t\t\t\t list_make1($1), @2);",
    "$$ = makeNotExpr(makeXmlExpr(IS_DOCUMENT, NULL, NIL,\n\t\t\t\t\t\t\t\t\t\t\t\t list_make1($1), @2),\n\t\t\t\t\t\t\t\t\t @2);","$$ = (Node *) makeFuncCall(SystemFuncName(\"is_normalized\"),\n\t\t\t\t\t\t\t\t\t\t\t   list_make1($1),\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @2);","$$ = (Node *) makeFuncCall(SystemFuncName(\"is_normalized\"),\n\t\t\t\t\t\t\t\t\t\t\t   list_make2($1, makeStringConst($3, @3)),\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @2);","$$ = makeNotExpr((Node *) makeFuncCall(SystemFuncName(\"is_normalized\"),\n\t\t\t\t\t\t\t\t\t\t\t\t\t\t   list_make1($1),\n\t\t\t\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t\t\t\t   @2),\n\t\t\t\t\t\t\t\t\t @2);","$$ = makeNotExpr((Node *) makeFuncCall(SystemFuncName(\"is_normalized\"),\n\t\t\t\t\t\t\t\t\t\t\t\t\t\t   list_make2($1, makeStringConst($4, @4)),\n\t\t\t\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t\t\t\t   @2),\n\t\t\t\t\t\t\t\t\t @2);","JsonFormat *format = makeJsonFormat(JS_FORMAT_DEFAULT, JS_ENC_DEFAULT, -1);\n\n\t\t\t\t\t$$ = makeJsonIsPredicate($1, format, $3, $4, @1);","JsonFormat *format = makeJsonFormat(JS_FORMAT_DEFAULT, JS_ENC_DEFAULT, -1);\n\n\t\t\t\t\t$$ = makeNotExpr(makeJsonIsPredicate($1, format, $4, $5, @1), @1);","/*\n\t\t\t\t\t * The SQL spec only allows DEFAULT in \"contextually typed\n\t\t\t\t\t * expressions\", but for us, it's easier to allow it in\n\t\t\t\t\t * any a_expr and then throw error during parse analysis\n\t\t\t\t\t * if it's in an inappropriate context.  This way also\n\t\t\t\t\t * lets us say something smarter than \"syntax error\".\n\t\t\t\t\t */\n\t\t\t\t\tSetToDefault *n = makeNode(SetToDefault);\n\n\t\t\t\t\t/* parse analysis will fill in the rest */\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;",
    "$$ = $1;","$$ = makeTypeCast($1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"+\", NULL, $2, @1);","$$ = doNegate($2, @1);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"+\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"-\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"*\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"/\", $1, $3, @2);",
    "$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"%\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"^\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"<\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \">\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"=\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"<=\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \">=\", $1, $3, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_OP, \"<>\", $1, $3, @2);",
    "$$ = (Node *) makeA_Expr(AEXPR_OP, $2, $1, $3, @2);","$$ = (Node *) makeA_Expr(AEXPR_OP, $1, NULL, $2, @1);","$$ = (Node *) makeSimpleA_Expr(AEXPR_DISTINCT, \"=\", $1, $5, @2);","$$ = (Node *) makeSimpleA_Expr(AEXPR_NOT_DISTINCT, \"=\", $1, $6, @2);","$$ = makeXmlExpr(IS_DOCUMENT, NULL, NIL,\n\t\t\t\t\t\t\t\t\t list_make1($1), @2);","$$ = makeNotExpr(makeXmlExpr(IS_DOCUMENT, NULL, NIL,\n\t\t\t\t\t\t\t\t\t\t\t\t list_make1($1), @2),\n\t\t\t\t\t\t\t\t\t @2);","$$ = $1;","$$ = $1;",
    "ParamRef   *p = makeNode(ParamRef);\n\n\t\t\t\t\tp->number = $1;\n\t\t\t\t\tp->location = @1;\n\t\t\t\t\tif ($2)\n\t\t\t\t\t{\n\t\t\t\t\t\tA_Indirection *n = makeNode(A_Indirection);\n\n\t\t\t\t\t\tn->arg = (Node *) p;\n\t\t\t\t\t\tn->indirection = check_indirection($2, yyscanner);\n\t\t\t\t\t\t$$ = (Node *) n;\n\t\t\t\t\t}\n\t\t\t\t\telse\n\t\t\t\t\t\t$$ = (Node *) p;","if ($4)\n\t\t\t\t\t{\n\t\t\t\t\t\tA_Indirection *n = makeNode(A_Indirection);\n\n\t\t\t\t\t\tn->arg = $2;\n\t\t\t\t\t\tn->indirection = check_indirection($4, yyscanner);\n\t\t\t\t\t\t$$ = (Node *) n;\n\t\t\t\t\t}\n\t\t\t\t\telse\n\t\t\t\t\t\t$$ = $2;","$$ = $1;","$$ = $1;","SubLink\t   *n = makeNode(SubLink);\n\n\t\t\t\t\tn->subLinkType = EXPR_SUBLINK;\n\t\t\t\t\tn->subLinkId = 0;\n\t\t\t\t\tn->testexpr = NULL;\n\t\t\t\t\tn->operName = NIL;\n\t\t\t\t\tn->subselect = $1;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","/*\n\t\t\t\t\t * Because the select_with_parens nonterminal is designed\n\t\t\t\t\t * to \"eat\" as many levels of parens as possible, the\n\t\t\t\t\t * '(' a_expr ')' opt_indirection production above will\n\t\t\t\t\t * fail to match a sub-SELECT with indirection decoration;\n\t\t\t\t\t * the sub-SELECT won't be regarded as an a_expr as long\n\t\t\t\t\t * as there are parens around it.  To support applying\n\t\t\t\t\t * subscripting or field selection to a sub-SELECT result,\n\t\t\t\t\t * we need this redundant-looking production.\n\t\t\t\t\t */\n\t\t\t\t\tSubLink\t   *n = makeNode(SubLink);\n\t\t\t\t\tA_Indirection *a = makeNode(A_Indirection);\n\n\t\t\t\t\tn->subLinkType = EXPR_SUBLINK;\n\t\t\t\t\tn->subLinkId = 0;\n\t\t\t\t\tn->testexpr = NULL;\n\t\t\t\t\tn->operName = NIL;\n\t\t\t\t\tn->subselect = $1;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\ta->arg = (Node *) n;\n\t\t\t\t\ta->indirection = check_indirection($2, yyscanner);\n\t\t\t\t\t$$ = (Node *) a;","SubLink\t   *n = makeNode(SubLink);\n\n\t\t\t\t\tn->subLinkType = EXISTS_SUBLINK;\n\t\t\t\t\tn->subLinkId = 0;\n\t\t\t\t\tn->testexpr = NULL;\n\t\t\t\t\tn->operName = NIL;\n\t\t\t\t\tn->subselect = $2;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","SubLink\t   *n = makeNode(SubLink);\n\n\t\t\t\t\tn->subLinkType = ARRAY_SUBLINK;\n\t\t\t\t\tn->subLinkId = 0;\n\t\t\t\t\tn->testexpr = NULL;\n\t\t\t\t\tn->operName = NIL;\n\t\t\t\t\tn->subselect = $2;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;",
    "A_ArrayExpr *n = castNode(A_ArrayExpr, $2);\n\n\t\t\t\t\t/* point outermost A_ArrayExpr to the ARRAY keyword */\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","RowExpr\t   *r = makeNode(RowExpr);\n\n\t\t\t\t\tr->args = $1;\n\t\t\t\t\tr->row_typeid = InvalidOid;\t/* not analyzed yet */\n\t\t\t\t\tr->colnames = NIL;\t/* to be filled in during analysis */\n\t\t\t\t\tr->row_format = COERCE_EXPLICIT_CALL; /* abuse */\n\t\t\t\t\tr->location = @1;\n\t\t\t\t\t$$ = (Node *) r;","RowExpr\t   *r = makeNode(RowExpr);\n\n\t\t\t\t\tr->args = $1;\n\t\t\t\t\tr->row_typeid = InvalidOid;\t/* not analyzed yet */\n\t\t\t\t\tr->colnames = NIL;\t/* to be filled in during analysis */\n\t\t\t\t\tr->row_format = COERCE_IMPLICIT_CAST; /* abuse */\n\t\t\t\t\tr->location = @1;\n\t\t\t\t\t$$ = (Node *) r;","GroupingFunc *g = makeNode(GroupingFunc);\n\n\t\t\t\t  g->args = $3;\n\t\t\t\t  g->location = @1;\n\t\t\t\t  $$ = (Node *) g;","$$ = (Node *) makeFuncCall($1, NIL,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","FuncCall   *n = makeFuncCall($1, $3,\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @1);\n\n\t\t\t\t\tn->agg_order = $4;\n\t\t\t\t\t$$ = (Node *) n;","FuncCall   *n = makeFuncCall($1, list_make1($4),\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @1);\n\n\t\t\t\t\tn->func_variadic = true;\n\t\t\t\t\tn->agg_order = $5;\n\t\t\t\t\t$$ = (Node *) n;","FuncCall   *n = makeFuncCall($1, lappend($3, $6),\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @1);\n\n\t\t\t\t\tn->func_variadic = true;\n\t\t\t\t\tn->agg_order = $7;\n\t\t\t\t\t$$ = (Node *) n;",
    "FuncCall   *n = makeFuncCall($1, $4,\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @1);\n\n\t\t\t\t\tn->agg_order = $5;\n\t\t\t\t\t/* Ideally we'd mark the FuncCall node to indicate\n\t\t\t\t\t * \"must be an aggregate\", but there's no provision\n\t\t\t\t\t * for that in FuncCall at the moment.\n\t\t\t\t\t */\n\t\t\t\t\t$$ = (Node *) n;","FuncCall   *n = makeFuncCall($1, $4,\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @1);\n\n\t\t\t\t\tn->agg_order = $5;\n\t\t\t\t\tn->agg_distinct = true;\n\t\t\t\t\t$$ = (Node *) n;","/*\n\t\t\t\t\t * We consider AGGREGATE(*) to invoke a parameterless\n\t\t\t\t\t * aggregate.  This does the right thing for COUNT(*),\n\t\t\t\t\t * and there are no other aggregates in SQL that accept\n\t\t\t\t\t * '*' as parameter.\n\t\t\t\t\t *\n\t\t\t\t\t * The FuncCall node is also marked agg_star = true,\n\t\t\t\t\t * so that later processing can detect what the argument\n\t\t\t\t\t * really was.\n\t\t\t\t\t */\n\t\t\t\t\tFuncCall   *n = makeFuncCall($1, NIL,\n\t\t\t\t\t\t\t\t\t\t\t\t COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t\t @1);\n\n\t\t\t\t\tn->agg_star = true;\n\t\t\t\t\t$$ = (Node *) n;","FuncCall   *n = (FuncCall *) $1;\n\n\t\t\t\t\t/*\n\t\t\t\t\t * The order clause for WITHIN GROUP and the one for\n\t\t\t\t\t * plain-aggregate ORDER BY share a field, so we have to\n\t\t\t\t\t * check here that at most one is present.  We also check\n\t\t\t\t\t * for DISTINCT and VARIADIC here to give a better error\n\t\t\t\t\t * location.  Other consistency checks are deferred to\n\t\t\t\t\t * parse analysis.\n\t\t\t\t\t */\n\t\t\t\t\tif ($2 != NIL)\n\t\t\t\t\t{\n\t\t\t\t\t\tif (n->agg_order != NIL)\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t errmsg(\"cannot use multiple ORDER BY clauses with WITHIN GROUP\"),\n\t\t\t\t\t\t\t\t\t parser_errposition(@2)));\n\t\t\t\t\t\tif (n->agg_distinct)\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t errmsg(\"cannot use DISTINCT with WITHIN GROUP\"),\n\t\t\t\t\t\t\t\t\t parser_errposition(@2)));\n\t\t\t\t\t\tif (n->func_variadic)\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t errmsg(\"cannot use VARIADIC with WITHIN GROUP\"),\n\t\t\t\t\t\t\t\t\t parser_errposition(@2)));\n\t\t\t\t\t\tn->agg_order = $2;\n\t\t\t\t\t\tn->agg_within_group = true;\n\t\t\t\t\t}\n\t\t\t\t\tn->agg_filter = $3;\n\t\t\t\t\tn->over = $4;\n\t\t\t\t\t$$ = (Node *) n;","JsonAggConstructor *n = IsA($1, JsonObjectAgg) ?\n\t\t\t\t\t\t((JsonObjectAgg *) $1)->constructor :\n\t\t\t\t\t\t((JsonArrayAgg *) $1)->constructor;\n\n\t\t\t\t\tn->agg_filter = $2;\n\t\t\t\t\tn->over = $3;\n\t\t\t\t\t$$ = (Node *) $1;","$$ = $1;","$$ = $1;","$$ = $1;",
    "$$ = $1;","$$ = (Node *) makeFuncCall(SystemFuncName(\"pg_collation_for\"),\n\t\t\t\t\t\t\t\t\t\t\t   list_make1($4),\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","$$ = makeSQLValueFunction(SVFOP_CURRENT_DATE, -1, @1);","$$ = makeSQLValueFunction(SVFOP_CURRENT_TIME, -1, @1);","$$ = makeSQLValueFunction(SVFOP_CURRENT_TIME_N, $3, @1);","$$ = makeSQLValueFunction(SVFOP_CURRENT_TIMESTAMP, -1, @1);","$$ = makeSQLValueFunction(SVFOP_CURRENT_TIMESTAMP_N, $3, @1);","$$ = makeSQLValueFunction(SVFOP_LOCALTIME, -1, @1);",
    "$$ = makeSQLValueFunction(SVFOP_LOCALTIME_N, $3, @1);","$$ = makeSQLValueFunction(SVFOP_LOCALTIMESTAMP, -1, @1);","$$ = makeSQLValueFunction(SVFOP_LOCALTIMESTAMP_N, $3, @1);","$$ = makeSQLValueFunction(SVFOP_CURRENT_ROLE, -1, @1);","$$ = makeSQLValueFunction(SVFOP_CURRENT_USER, -1, @1);","$$ = makeSQLValueFunction(SVFOP_SESSION_USER, -1, @1);","$$ = (Node *) makeFuncCall(SystemFuncName(\"system_user\"),\n\t\t\t\t\t\t\t\t\t\t\t   NIL,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","$$ = makeSQLValueFunction(SVFOP_USER, -1, @1);",
    "$$ = makeSQLValueFunction(SVFOP_CURRENT_CATALOG, -1, @1);","$$ = makeSQLValueFunction(SVFOP_CURRENT_SCHEMA, -1, @1);","$$ = makeTypeCast($3, $5, @1);","$$ = (Node *) makeFuncCall(SystemFuncName(\"extract\"),\n\t\t\t\t\t\t\t\t\t\t\t   $3,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","$$ = (Node *) makeFuncCall(SystemFuncName(\"normalize\"),\n\t\t\t\t\t\t\t\t\t\t\t   list_make1($3),\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","$$ = (Node *) makeFuncCall(SystemFuncName(\"normalize\"),\n\t\t\t\t\t\t\t\t\t\t\t   list_make2($3, makeStringConst($5, @5)),\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","$$ = (Node *) makeFuncCall(SystemFuncName(\"overlay\"),\n\t\t\t\t\t\t\t\t\t\t\t   $3,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","/*\n\t\t\t\t\t * allow functions named overlay() to be called without\n\t\t\t\t\t * special syntax\n\t\t\t\t\t */\n\t\t\t\t\t$$ = (Node *) makeFuncCall(list_make1(makeString(\"overlay\")),\n\t\t\t\t\t\t\t\t\t\t\t   $3,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t   @1);",
    "/*\n\t\t\t\t\t * position(A in B) is converted to position(B, A)\n\t\t\t\t\t *\n\t\t\t\t\t * We deliberately don't offer a \"plain syntax\" option\n\t\t\t\t\t * for position(), because the reversal of the arguments\n\t\t\t\t\t * creates too much risk of confusion.\n\t\t\t\t\t */\n\t\t\t\t\t$$ = (Node *) makeFuncCall(SystemFuncName(\"position\"),\n\t\t\t\t\t\t\t\t\t\t\t   $3,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","/* substring(A from B for C) is converted to\n\t\t\t\t\t * substring(A, B, C) - thomas 2000-11-28\n\t\t\t\t\t */\n\t\t\t\t\t$$ = (Node *) makeFuncCall(SystemFuncName(\"substring\"),\n\t\t\t\t\t\t\t\t\t\t\t   $3,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","/*\n\t\t\t\t\t * allow functions named substring() to be called without\n\t\t\t\t\t * special syntax\n\t\t\t\t\t */\n\t\t\t\t\t$$ = (Node *) makeFuncCall(list_make1(makeString(\"substring\")),\n\t\t\t\t\t\t\t\t\t\t\t   $3,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","/* TREAT(expr AS target) converts expr of a particular type to target,\n\t\t\t\t\t * which is defined to be a subtype of the original expression.\n\t\t\t\t\t * In SQL99, this is intended for use with structured UDTs,\n\t\t\t\t\t * but let's make this a generally useful form allowing stronger\n\t\t\t\t\t * coercions than are handled by implicit casting.\n\t\t\t\t\t *\n\t\t\t\t\t * Convert SystemTypeName() to SystemFuncName() even though\n\t\t\t\t\t * at the moment they result in the same thing.\n\t\t\t\t\t */\n\t\t\t\t\t$$ = (Node *) makeFuncCall(SystemFuncName(strVal(llast($5->names))),\n\t\t\t\t\t\t\t\t\t\t\t   list_make1($3),\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_EXPLICIT_CALL,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","/* various trim expressions are defined in SQL\n\t\t\t\t\t * - thomas 1997-07-19\n\t\t\t\t\t */\n\t\t\t\t\t$$ = (Node *) makeFuncCall(SystemFuncName(\"btrim\"),\n\t\t\t\t\t\t\t\t\t\t\t   $4,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","$$ = (Node *) makeFuncCall(SystemFuncName(\"ltrim\"),\n\t\t\t\t\t\t\t\t\t\t\t   $4,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","$$ = (Node *) makeFuncCall(SystemFuncName(\"rtrim\"),\n\t\t\t\t\t\t\t\t\t\t\t   $4,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","$$ = (Node *) makeFuncCall(SystemFuncName(\"btrim\"),\n\t\t\t\t\t\t\t\t\t\t\t   $3,\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);",
    "$$ = (Node *) makeSimpleA_Expr(AEXPR_NULLIF, \"=\", $3, $5, @1);","CoalesceExpr *c = makeNode(CoalesceExpr);\n\n\t\t\t\t\tc->args = $3;\n\t\t\t\t\tc->location = @1;\n\t\t\t\t\t$$ = (Node *) c;","MinMaxExpr *v = makeNode(MinMaxExpr);\n\n\t\t\t\t\tv->args = $3;\n\t\t\t\t\tv->op = IS_GREATEST;\n\t\t\t\t\tv->location = @1;\n\t\t\t\t\t$$ = (Node *) v;","MinMaxExpr *v = makeNode(MinMaxExpr);\n\n\t\t\t\t\tv->args = $3;\n\t\t\t\t\tv->op = IS_LEAST;\n\t\t\t\t\tv->location = @1;\n\t\t\t\t\t$$ = (Node *) v;","$$ = makeXmlExpr(IS_XMLCONCAT, NULL, NIL, $3, @1);","$$ = makeXmlExpr(IS_XMLELEMENT, $4, NIL, NIL, @1);","$$ = makeXmlExpr(IS_XMLELEMENT, $4, $6, NIL, @1);","$$ = makeXmlExpr(IS_XMLELEMENT, $4, NIL, $6, @1);",
    "$$ = makeXmlExpr(IS_XMLELEMENT, $4, $6, $8, @1);","/* xmlexists(A PASSING [BY REF] B [BY REF]) is\n\t\t\t\t\t * converted to xmlexists(A, B)*/\n\t\t\t\t\t$$ = (Node *) makeFuncCall(SystemFuncName(\"xmlexists\"),\n\t\t\t\t\t\t\t\t\t\t\t   list_make2($3, $4),\n\t\t\t\t\t\t\t\t\t\t\t   COERCE_SQL_SYNTAX,\n\t\t\t\t\t\t\t\t\t\t\t   @1);","$$ = makeXmlExpr(IS_XMLFOREST, NULL, $3, NIL, @1);","XmlExpr *x = (XmlExpr *)\n\t\t\t\t\t\tmakeXmlExpr(IS_XMLPARSE, NULL, NIL,\n\t\t\t\t\t\t\t\t\tlist_make2($4, makeBoolAConst($5, -1)),\n\t\t\t\t\t\t\t\t\t@1);\n\n\t\t\t\t\tx->xmloption = $3;\n\t\t\t\t\t$$ = (Node *) x;","$$ = makeXmlExpr(IS_XMLPI, $4, NULL, NIL, @1);","$$ = makeXmlExpr(IS_XMLPI, $4, NULL, list_make1($6), @1);","$$ = makeXmlExpr(IS_XMLROOT, NULL, NIL,\n\t\t\t\t\t\t\t\t\t list_make3($3, $5, $6), @1);","XmlSerialize *n = makeNode(XmlSerialize);\n\n\t\t\t\t\tn->xmloption = $3;\n\t\t\t\t\tn->expr = $4;\n\t\t\t\t\tn->typeName = $6;\n\t\t\t\t\tn->indent = $7;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;",
    "/* Support for legacy (non-standard) json_object() */\n\t\t\t\t\t$$ = (Node *) makeFuncCall(SystemFuncName(\"json_object\"),\n\t\t\t\t\t\t\t\t\t\t\t   $3, COERCE_EXPLICIT_CALL, @1);","JsonObjectConstructor *n = makeNode(JsonObjectConstructor);\n\n\t\t\t\t\tn->exprs = $3;\n\t\t\t\t\tn->absent_on_null = $4;\n\t\t\t\t\tn->unique = $5;\n\t\t\t\t\tn->output = (JsonOutput *) $6;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","JsonObjectConstructor *n = makeNode(JsonObjectConstructor);\n\n\t\t\t\t\tn->exprs = NULL;\n\t\t\t\t\tn->absent_on_null = false;\n\t\t\t\t\tn->unique = false;\n\t\t\t\t\tn->output = (JsonOutput *) $3;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","JsonArrayConstructor *n = makeNode(JsonArrayConstructor);\n\n\t\t\t\t\tn->exprs = $3;\n\t\t\t\t\tn->absent_on_null = $4;\n\t\t\t\t\tn->output = (JsonOutput *) $5;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","JsonArrayQueryConstructor *n = makeNode(JsonArrayQueryConstructor);\n\n\t\t\t\t\tn->query = $3;\n\t\t\t\t\tn->format = (JsonFormat *) $4;\n\t\t\t\t\tn->absent_on_null = true;\t/* XXX */\n\t\t\t\t\tn->output = (JsonOutput *) $5;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","JsonArrayConstructor *n = makeNode(JsonArrayConstructor);\n\n\t\t\t\t\tn->exprs = NIL;\n\t\t\t\t\tn->absent_on_null = true;\n\t\t\t\t\tn->output = (JsonOutput *) $3;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","$$ = $2;","$$ = makeNullAConst(-1);",
    "$$ = makeIntConst(XML_STANDALONE_YES, -1);","$$ = makeIntConst(XML_STANDALONE_NO, -1);","$$ = makeIntConst(XML_STANDALONE_NO_VALUE, -1);","$$ = makeIntConst(XML_STANDALONE_OMITTED, -1);","$$ = $3;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeNode(ResTarget);\n\t\t\t\t\t$$->name = $3;\n\t\t\t\t\t$$->indirection = NIL;\n\t\t\t\t\t$$->val = (Node *) $1;\n\t\t\t\t\t$$->location = @1;",
    "$$ = makeNode(ResTarget);\n\t\t\t\t\t$$->name = NULL;\n\t\t\t\t\t$$->indirection = NIL;\n\t\t\t\t\t$$->val = (Node *) $1;\n\t\t\t\t\t$$->location = @1;","$$ = XMLOPTION_DOCUMENT;","$$ = XMLOPTION_CONTENT;","$$ = true;","$$ = false;","$$ = false;","$$ = true;","$$ = false;",
    "$$ = false;","$$ = $2;","$$ = $2;","$$ = $3;","$$ = $3;","","","$$ = $4;",
    "$$ = NIL;","$$ = $4;","$$ = NULL;","$$ = $2;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $3);","WindowDef  *n = $3;\n\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\t$$ = n;",
    "$$ = $2;","WindowDef  *n = makeNode(WindowDef);\n\n\t\t\t\t\tn->name = $2;\n\t\t\t\t\tn->refname = NULL;\n\t\t\t\t\tn->partitionClause = NIL;\n\t\t\t\t\tn->orderClause = NIL;\n\t\t\t\t\tn->frameOptions = FRAMEOPTION_DEFAULTS;\n\t\t\t\t\tn->startOffset = NULL;\n\t\t\t\t\tn->endOffset = NULL;\n\t\t\t\t\tn->location = @2;\n\t\t\t\t\t$$ = n;","$$ = NULL;","WindowDef  *n = makeNode(WindowDef);\n\n\t\t\t\t\tn->name = NULL;\n\t\t\t\t\tn->refname = $2;\n\t\t\t\t\tn->partitionClause = $3;\n\t\t\t\t\tn->orderClause = $4;\n\t\t\t\t\t/* copy relevant fields of opt_frame_clause */\n\t\t\t\t\tn->frameOptions = $5->frameOptions;\n\t\t\t\t\tn->startOffset = $5->startOffset;\n\t\t\t\t\tn->endOffset = $5->endOffset;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = n;","$$ = $1;","","$$ = $3;","$$ = NIL;",
    "WindowDef  *n = $2;\n\n\t\t\t\t\tn->frameOptions |= FRAMEOPTION_NONDEFAULT | FRAMEOPTION_RANGE;\n\t\t\t\t\tn->frameOptions |= $3;\n\t\t\t\t\t$$ = n;","WindowDef  *n = $2;\n\n\t\t\t\t\tn->frameOptions |= FRAMEOPTION_NONDEFAULT | FRAMEOPTION_ROWS;\n\t\t\t\t\tn->frameOptions |= $3;\n\t\t\t\t\t$$ = n;","WindowDef  *n = $2;\n\n\t\t\t\t\tn->frameOptions |= FRAMEOPTION_NONDEFAULT | FRAMEOPTION_GROUPS;\n\t\t\t\t\tn->frameOptions |= $3;\n\t\t\t\t\t$$ = n;","WindowDef  *n = makeNode(WindowDef);\n\n\t\t\t\t\tn->frameOptions = FRAMEOPTION_DEFAULTS;\n\t\t\t\t\tn->startOffset = NULL;\n\t\t\t\t\tn->endOffset = NULL;\n\t\t\t\t\t$$ = n;","WindowDef  *n = $1;\n\n\t\t\t\t\t/* reject invalid cases */\n\t\t\t\t\tif (n->frameOptions & FRAMEOPTION_START_UNBOUNDED_FOLLOWING)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_WINDOWING_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"frame start cannot be UNBOUNDED FOLLOWING\"),\n\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\tif (n->frameOptions & FRAMEOPTION_START_OFFSET_FOLLOWING)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_WINDOWING_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"frame starting from following row cannot end with current row\"),\n\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\tn->frameOptions |= FRAMEOPTION_END_CURRENT_ROW;\n\t\t\t\t\t$$ = n;","WindowDef  *n1 = $2;\n\t\t\t\t\tWindowDef  *n2 = $4;\n\n\t\t\t\t\t/* form merged options */\n\t\t\t\t\tint\t\tframeOptions = n1->frameOptions;\n\t\t\t\t\t/* shift converts START_ options to END_ options */\n\t\t\t\t\tframeOptions |= n2->frameOptions << 1;\n\t\t\t\t\tframeOptions |= FRAMEOPTION_BETWEEN;\n\t\t\t\t\t/* reject invalid cases */\n\t\t\t\t\tif (frameOptions & FRAMEOPTION_START_UNBOUNDED_FOLLOWING)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_WINDOWING_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"frame start cannot be UNBOUNDED FOLLOWING\"),\n\t\t\t\t\t\t\t\t parser_errposition(@2)));\n\t\t\t\t\tif (frameOptions & FRAMEOPTION_END_UNBOUNDED_PRECEDING)\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_WINDOWING_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"frame end cannot be UNBOUNDED PRECEDING\"),\n\t\t\t\t\t\t\t\t parser_errposition(@4)));\n\t\t\t\t\tif ((frameOptions & FRAMEOPTION_START_CURRENT_ROW) &&\n\t\t\t\t\t\t(frameOptions & FRAMEOPTION_END_OFFSET_PRECEDING))\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_WINDOWING_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"frame starting from current row cannot have preceding rows\"),\n\t\t\t\t\t\t\t\t parser_errposition(@4)));\n\t\t\t\t\tif ((frameOptions & FRAMEOPTION_START_OFFSET_FOLLOWING) &&\n\t\t\t\t\t\t(frameOptions & (FRAMEOPTION_END_OFFSET_PRECEDING |\n\t\t\t\t\t\t\t\t\t\t FRAMEOPTION_END_CURRENT_ROW)))\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_WINDOWING_ERROR),\n\t\t\t\t\t\t\t\t errmsg(\"frame starting from following row cannot have preceding rows\"),\n\t\t\t\t\t\t\t\t parser_errposition(@4)));\n\t\t\t\t\tn1->frameOptions = frameOptions;\n\t\t\t\t\tn1->endOffset = n2->startOffset;\n\t\t\t\t\t$$ = n1;","WindowDef  *n = makeNode(WindowDef);\n\n\t\t\t\t\tn->frameOptions = FRAMEOPTION_START_UNBOUNDED_PRECEDING;\n\t\t\t\t\tn->startOffset = NULL;\n\t\t\t\t\tn->endOffset = NULL;\n\t\t\t\t\t$$ = n;","WindowDef  *n = makeNode(WindowDef);\n\n\t\t\t\t\tn->frameOptions = FRAMEOPTION_START_UNBOUNDED_FOLLOWING;\n\t\t\t\t\tn->startOffset = NULL;\n\t\t\t\t\tn->endOffset = NULL;\n\t\t\t\t\t$$ = n;",
    "WindowDef  *n = makeNode(WindowDef);\n\n\t\t\t\t\tn->frameOptions = FRAMEOPTION_START_CURRENT_ROW;\n\t\t\t\t\tn->startOffset = NULL;\n\t\t\t\t\tn->endOffset = NULL;\n\t\t\t\t\t$$ = n;","WindowDef  *n = makeNode(WindowDef);\n\n\t\t\t\t\tn->frameOptions = FRAMEOPTION_START_OFFSET_PRECEDING;\n\t\t\t\t\tn->startOffset = $1;\n\t\t\t\t\tn->endOffset = NULL;\n\t\t\t\t\t$$ = n;","WindowDef  *n = makeNode(WindowDef);\n\n\t\t\t\t\tn->frameOptions = FRAMEOPTION_START_OFFSET_FOLLOWING;\n\t\t\t\t\tn->startOffset = $1;\n\t\t\t\t\tn->endOffset = NULL;\n\t\t\t\t\t$$ = n;","$$ = FRAMEOPTION_EXCLUDE_CURRENT_ROW;","$$ = FRAMEOPTION_EXCLUDE_GROUP;","$$ = FRAMEOPTION_EXCLUDE_TIES;","$$ = 0;","$$ = 0;",
    "$$ = $3;","$$ = NIL;","$$ = lappend($2, $4);","$$ = $3;","$$ = NIL;","$$ = lappend($2, $4);","$$ = ANY_SUBLINK;","$$ = ANY_SUBLINK;",
    "$$ = ALL_SUBLINK;","$$ = $1;","$$ = $1;","$$ = \"+\";","$$ = \"-\";","$$ = \"*\";","$$ = \"/\";","$$ = \"%\";",
    "$$ = \"^\";","$$ = \"<\";","$$ = \">\";","$$ = \"=\";","$$ = \"<=\";","$$ = \">=\";","$$ = \"<>\";","$$ = list_make1(makeString($1));",
    "$$ = $3;","$$ = list_make1(makeString($1));","$$ = $3;","$$ = list_make1(makeString($1));","$$ = $3;","$$ = list_make1(makeString(\"~~\"));","$$ = list_make1(makeString(\"!~~\"));","$$ = list_make1(makeString(\"~~*\"));",
    "$$ = list_make1(makeString(\"!~~*\"));","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = $1;","NamedArgExpr *na = makeNode(NamedArgExpr);\n\n\t\t\t\t\tna->name = $1;\n\t\t\t\t\tna->arg = (Expr *) $3;\n\t\t\t\t\tna->argnumber = -1;\t\t/* until determined */\n\t\t\t\t\tna->location = @1;\n\t\t\t\t\t$$ = (Node *) na;","NamedArgExpr *na = makeNode(NamedArgExpr);\n\n\t\t\t\t\tna->name = $1;\n\t\t\t\t\tna->arg = (Expr *) $3;\n\t\t\t\t\tna->argnumber = -1;\t\t/* until determined */\n\t\t\t\t\tna->location = @1;\n\t\t\t\t\t$$ = (Node *) na;",
    "$$ = $1;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeAArrayExpr($2, @1);","$$ = makeAArrayExpr($2, @1);","$$ = makeAArrayExpr(NIL, @1);","$$ = list_make1($1);",
    "$$ = lappend($1, $3);","$$ = list_make2(makeStringConst($1, @1), $3);","$$ = $1;","$$ = \"year\";","$$ = \"month\";","$$ = \"day\";","$$ = \"hour\";","$$ = \"minute\";",
    "$$ = \"second\";","$$ = $1;","$$ = \"NFC\";","$$ = \"NFD\";","$$ = \"NFKC\";","$$ = \"NFKD\";","/* overlay(A PLACING B FROM C FOR D) is converted to overlay(A, B, C, D) */\n\t\t\t\t\t$$ = list_make4($1, $3, $5, $7);","/* overlay(A PLACING B FROM C) is converted to overlay(A, B, C) */\n\t\t\t\t\t$$ = list_make3($1, $3, $5);",
    "$$ = list_make2($3, $1);","$$ = list_make3($1, $3, $5);","/* not legal per SQL, but might as well allow it */\n\t\t\t\t\t$$ = list_make3($1, $5, $3);","/*\n\t\t\t\t\t * Because we aren't restricting data types here, this\n\t\t\t\t\t * syntax can end up resolving to textregexsubstr().\n\t\t\t\t\t * We've historically allowed that to happen, so continue\n\t\t\t\t\t * to accept it.  However, ruleutils.c will reverse-list\n\t\t\t\t\t * such a call in regular function call syntax.\n\t\t\t\t\t */\n\t\t\t\t\t$$ = list_make2($1, $3);","/* not legal per SQL */\n\n\t\t\t\t\t/*\n\t\t\t\t\t * Since there are no cases where this syntax allows\n\t\t\t\t\t * a textual FOR value, we forcibly cast the argument\n\t\t\t\t\t * to int4.  The possible matches in pg_proc are\n\t\t\t\t\t * substring(text,int4) and substring(text,text),\n\t\t\t\t\t * and we don't want the parser to choose the latter,\n\t\t\t\t\t * which it is likely to do if the second argument\n\t\t\t\t\t * is unknown or doesn't have an implicit cast to int4.\n\t\t\t\t\t */\n\t\t\t\t\t$$ = list_make3($1, makeIntConst(1, -1),\n\t\t\t\t\t\t\t\t\tmakeTypeCast($3,\n\t\t\t\t\t\t\t\t\t\t\t\t SystemTypeName(\"int4\"), -1));","$$ = list_make3($1, $3, $5);","$$ = lappend($3, $1);","$$ = $2;",
    "$$ = $1;","SubLink\t   *n = makeNode(SubLink);\n\n\t\t\t\t\tn->subselect = $1;\n\t\t\t\t\t/* other fields will be filled later */\n\t\t\t\t\t$$ = (Node *) n;","$$ = (Node *) $2;","CaseExpr   *c = makeNode(CaseExpr);\n\n\t\t\t\t\tc->casetype = InvalidOid; /* not analyzed yet */\n\t\t\t\t\tc->arg = (Expr *) $2;\n\t\t\t\t\tc->args = $3;\n\t\t\t\t\tc->defresult = (Expr *) $4;\n\t\t\t\t\tc->location = @1;\n\t\t\t\t\t$$ = (Node *) c;","$$ = list_make1($1);","$$ = lappend($1, $2);","CaseWhen   *w = makeNode(CaseWhen);\n\n\t\t\t\t\tw->expr = (Expr *) $2;\n\t\t\t\t\tw->result = (Expr *) $4;\n\t\t\t\t\tw->location = @1;\n\t\t\t\t\t$$ = (Node *) w;","$$ = $2;",
    "$$ = NULL;","$$ = $1;","$$ = NULL;","$$ = makeColumnRef($1, NIL, @1, yyscanner);","$$ = makeColumnRef($1, $2, @1, yyscanner);","$$ = (Node *) makeString($2);","$$ = (Node *) makeNode(A_Star);","A_Indices *ai = makeNode(A_Indices);\n\n\t\t\t\t\tai->is_slice = false;\n\t\t\t\t\tai->lidx = NULL;\n\t\t\t\t\tai->uidx = $2;\n\t\t\t\t\t$$ = (Node *) ai;",
    "A_Indices *ai = makeNode(A_Indices);\n\n\t\t\t\t\tai->is_slice = true;\n\t\t\t\t\tai->lidx = $2;\n\t\t\t\t\tai->uidx = $4;\n\t\t\t\t\t$$ = (Node *) ai;","$$ = $1;","$$ = NULL;","$$ = list_make1($1);","$$ = lappend($1, $2);","$$ = NIL;","$$ = lappend($1, $2);","",
    "","/* formatted_expr will be set during parse-analysis. */\n\t\t\t\t$$ = (Node *) makeJsonValueExpr((Expr *) $1, NULL,\n\t\t\t\t\t\t\t\t\t\t\t\tcastNode(JsonFormat, $2));","$$ = (Node *) makeJsonFormat(JS_FORMAT_JSON, $3, @1);","$$ = (Node *) makeJsonFormat(JS_FORMAT_DEFAULT, JS_ENC_DEFAULT, -1);","$$ = makeJsonEncoding($2);","$$ = JS_ENC_DEFAULT;","JsonOutput *n = makeNode(JsonOutput);\n\n\t\t\t\t\tn->typeName = $2;\n\t\t\t\t\tn->returning = makeNode(JsonReturning);\n\t\t\t\t\tn->returning->format = (JsonFormat *) $3;\n\t\t\t\t\t$$ = (Node *) n;","$$ = NULL;",
    "$$ = JS_TYPE_ANY;","$$ = JS_TYPE_ANY;","$$ = JS_TYPE_ARRAY;","$$ = JS_TYPE_OBJECT;","$$ = JS_TYPE_SCALAR;","$$ = true;","$$ = true;","$$ = false;",
    "$$ = false;","","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeJsonKeyValue($1, $3);","$$ = makeJsonKeyValue($1, $3);","$$ = false;","$$ = true;",
    "$$ = false;","$$ = false;","$$ = true;","$$ = true;","$$ = list_make1($1);","$$ = lappend($1, $3);","JsonObjectAgg *n = makeNode(JsonObjectAgg);\n\n\t\t\t\t\tn->arg = (JsonKeyValue *) $3;\n\t\t\t\t\tn->absent_on_null = $4;\n\t\t\t\t\tn->unique = $5;\n\t\t\t\t\tn->constructor = makeNode(JsonAggConstructor);\n\t\t\t\t\tn->constructor->output = (JsonOutput *) $6;\n\t\t\t\t\tn->constructor->agg_order = NULL;\n\t\t\t\t\tn->constructor->location = @1;\n\t\t\t\t\t$$ = (Node *) n;","JsonArrayAgg *n = makeNode(JsonArrayAgg);\n\n\t\t\t\t\tn->arg = (JsonValueExpr *) $3;\n\t\t\t\t\tn->absent_on_null = $5;\n\t\t\t\t\tn->constructor = makeNode(JsonAggConstructor);\n\t\t\t\t\tn->constructor->agg_order = $4;\n\t\t\t\t\tn->constructor->output = (JsonOutput *) $6;\n\t\t\t\t\tn->constructor->location = @1;\n\t\t\t\t\t$$ = (Node *) n;",
    "$$ = $3;","$$ = NIL;","$$ = $1;","$$ = NIL;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeNode(ResTarget);\n\t\t\t\t\t$$->name = $3;\n\t\t\t\t\t$$->indirection = NIL;\n\t\t\t\t\t$$->val = (Node *) $1;\n\t\t\t\t\t$$->location = @1;","$$ = makeNode(ResTarget);\n\t\t\t\t\t$$->name = $2;\n\t\t\t\t\t$$->indirection = NIL;\n\t\t\t\t\t$$->val = (Node *) $1;\n\t\t\t\t\t$$->location = @1;",
    "$$ = makeNode(ResTarget);\n\t\t\t\t\t$$->name = NULL;\n\t\t\t\t\t$$->indirection = NIL;\n\t\t\t\t\t$$->val = (Node *) $1;\n\t\t\t\t\t$$->location = @1;","ColumnRef  *n = makeNode(ColumnRef);\n\n\t\t\t\t\tn->fields = list_make1(makeNode(A_Star));\n\t\t\t\t\tn->location = @1;\n\n\t\t\t\t\t$$ = makeNode(ResTarget);\n\t\t\t\t\t$$->name = NULL;\n\t\t\t\t\t$$->indirection = NIL;\n\t\t\t\t\t$$->val = (Node *) n;\n\t\t\t\t\t$$->location = @1;","$$ = list_make1($1);","$$ = lappend($1, $3);","$$ = makeRangeVar(NULL, $1, @1);","$$ = makeRangeVarFromQualifiedName($1, $2, @1, yyscanner);","$$ = list_make1(makeString($1));","$$ = lappend($1, makeString($3));",
    "$$ = $1;","$$ = $1;","$$ = $1;","$$ = list_make1(makeString($1));","$$ = check_func_name(lcons(makeString($1), $2),\n\t\t\t\t\t\t\t\t\t\t\t yyscanner);","$$ = makeIntConst($1, @1);","$$ = makeFloatConst($1, @1);","$$ = makeStringConst($1, @1);",
    "$$ = makeBitStringConst($1, @1);","/* This is a bit constant per SQL99:\n\t\t\t\t\t * Without Feature F511, \"BIT data type\",\n\t\t\t\t\t * a <general literal> shall not be a\n\t\t\t\t\t * <bit string literal> or a <hex string literal>.\n\t\t\t\t\t */\n\t\t\t\t\t$$ = makeBitStringConst($1, @1);","/* generic type 'literal' syntax */\n\t\t\t\t\tTypeName   *t = makeTypeNameFromNameList($1);\n\n\t\t\t\t\tt->location = @1;\n\t\t\t\t\t$$ = makeStringConstCast($2, @2, t);","/* generic syntax with a type modifier */\n\t\t\t\t\tTypeName   *t = makeTypeNameFromNameList($1);\n\t\t\t\t\tListCell   *lc;\n\n\t\t\t\t\t/*\n\t\t\t\t\t * We must use func_arg_list and opt_sort_clause in the\n\t\t\t\t\t * production to avoid reduce/reduce conflicts, but we\n\t\t\t\t\t * don't actually wish to allow NamedArgExpr in this\n\t\t\t\t\t * context, nor ORDER BY.\n\t\t\t\t\t */\n\t\t\t\t\tforeach(lc, $3)\n\t\t\t\t\t{\n\t\t\t\t\t\tNamedArgExpr *arg = (NamedArgExpr *) lfirst(lc);\n\n\t\t\t\t\t\tif (IsA(arg, NamedArgExpr))\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t errmsg(\"type modifier cannot have parameter name\"),\n\t\t\t\t\t\t\t\t\t parser_errposition(arg->location)));\n\t\t\t\t\t}\n\t\t\t\t\tif ($4 != NIL)\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t errmsg(\"type modifier cannot have ORDER BY\"),\n\t\t\t\t\t\t\t\t\t parser_errposition(@4)));\n\n\t\t\t\t\tt->typmods = $3;\n\t\t\t\t\tt->location = @1;\n\t\t\t\t\t$$ = makeStringConstCast($6, @6, t);","$$ = makeStringConstCast($2, @2, $1);","TypeName   *t = $1;\n\n\t\t\t\t\tt->typmods = $3;\n\t\t\t\t\t$$ = makeStringConstCast($2, @2, t);","TypeName   *t = $1;\n\n\t\t\t\t\tt->typmods = list_make2(makeIntConst(INTERVAL_FULL_RANGE, -1),\n\t\t\t\t\t\t\t\t\t\t\tmakeIntConst($3, @3));\n\t\t\t\t\t$$ = makeStringConstCast($5, @5, t);","$$ = makeBoolAConst(true, @1);",
    "$$ = makeBoolAConst(false, @1);","$$ = makeNullAConst(@1);","$$ = $1;","$$ = $1;","$$ = $1;","$$ = + $2;","$$ = - $2;","RoleSpec   *spc = (RoleSpec *) $1;\n\n\t\t\t\t\tswitch (spc->roletype)\n\t\t\t\t\t{\n\t\t\t\t\t\tcase ROLESPEC_CSTRING:\n\t\t\t\t\t\t\t$$ = spc->rolename;\n\t\t\t\t\t\t\tbreak;\n\t\t\t\t\t\tcase ROLESPEC_PUBLIC:\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_RESERVED_NAME),\n\t\t\t\t\t\t\t\t\t errmsg(\"role name \\\"%s\\\" is reserved\",\n\t\t\t\t\t\t\t\t\t\t\t\"public\"),\n\t\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t\t\tbreak;\n\t\t\t\t\t\tcase ROLESPEC_SESSION_USER:\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_RESERVED_NAME),\n\t\t\t\t\t\t\t\t\t errmsg(\"%s cannot be used as a role name here\",\n\t\t\t\t\t\t\t\t\t\t\t\"SESSION_USER\"),\n\t\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t\t\tbreak;\n\t\t\t\t\t\tcase ROLESPEC_CURRENT_USER:\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_RESERVED_NAME),\n\t\t\t\t\t\t\t\t\t errmsg(\"%s cannot be used as a role name here\",\n\t\t\t\t\t\t\t\t\t\t\t\"CURRENT_USER\"),\n\t\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t\t\tbreak;\n\t\t\t\t\t\tcase ROLESPEC_CURRENT_ROLE:\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_RESERVED_NAME),\n\t\t\t\t\t\t\t\t\t errmsg(\"%s cannot be used as a role name here\",\n\t\t\t\t\t\t\t\t\t\t\t\"CURRENT_ROLE\"),\n\t\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t\t\tbreak;\n\t\t\t\t\t}",
    "/*\n\t\t\t\t\t * \"public\" and \"none\" are not keywords, but they must\n\t\t\t\t\t * be treated specially here.\n\t\t\t\t\t */\n\t\t\t\t\tRoleSpec   *n;\n\n\t\t\t\t\tif (strcmp($1, \"public\") == 0)\n\t\t\t\t\t{\n\t\t\t\t\t\tn = (RoleSpec *) makeRoleSpec(ROLESPEC_PUBLIC, @1);\n\t\t\t\t\t\tn->roletype = ROLESPEC_PUBLIC;\n\t\t\t\t\t}\n\t\t\t\t\telse if (strcmp($1, \"none\") == 0)\n\t\t\t\t\t{\n\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t(errcode(ERRCODE_RESERVED_NAME),\n\t\t\t\t\t\t\t\t errmsg(\"role name \\\"%s\\\" is reserved\",\n\t\t\t\t\t\t\t\t\t\t\"none\"),\n\t\t\t\t\t\t\t\t parser_errposition(@1)));\n\t\t\t\t\t}\n\t\t\t\t\telse\n\t\t\t\t\t{\n\t\t\t\t\t\tn = makeRoleSpec(ROLESPEC_CSTRING, @1);\n\t\t\t\t\t\tn->rolename = pstrdup($1);\n\t\t\t\t\t}\n\t\t\t\t\t$$ = n;","$$ = makeRoleSpec(ROLESPEC_CURRENT_ROLE, @1);","$$ = makeRoleSpec(ROLESPEC_CURRENT_USER, @1);","$$ = makeRoleSpec(ROLESPEC_SESSION_USER, @1);","$$ = list_make1($1);","$$ = lappend($1, $3);","SelectStmt *n = makeNode(SelectStmt);\n\n\t\t\t\t\tn->distinctClause = $1;\n\t\t\t\t\tn->targetList = $2;\n\t\t\t\t\tn->fromClause = $3;\n\t\t\t\t\tn->whereClause = $4;\n\t\t\t\t\tn->groupClause = ($5)->list;\n\t\t\t\t\tn->groupDistinct = ($5)->distinct;\n\t\t\t\t\tn->havingClause = $6;\n\t\t\t\t\tn->windowClause = $7;\n\t\t\t\t\tn->sortClause = $8;\n\t\t\t\t\tif ($9)\n\t\t\t\t\t{\n\t\t\t\t\t\tn->limitOffset = $9->limitOffset;\n\t\t\t\t\t\tn->limitCount = $9->limitCount;\n\t\t\t\t\t\tif (!n->sortClause &&\n\t\t\t\t\t\t\t$9->limitOption == LIMIT_OPTION_WITH_TIES)\n\t\t\t\t\t\t\tereport(ERROR,\n\t\t\t\t\t\t\t\t\t(errcode(ERRCODE_SYNTAX_ERROR),\n\t\t\t\t\t\t\t\t\t errmsg(\"WITH TIES cannot be specified without ORDER BY clause\")));\n\t\t\t\t\t\tn->limitOption = $9->limitOption;\n\t\t\t\t\t}\n\t\t\t\t\tn->lockingClause = $10;\n\t\t\t\t\t$$ = (Node *) n;","PLAssignStmt *n = makeNode(PLAssignStmt);\n\n\t\t\t\t\tn->name = $1;\n\t\t\t\t\tn->indirection = check_indirection($2, yyscanner);\n\t\t\t\t\t/* nnames will be filled by calling production */\n\t\t\t\t\tn->val = (SelectStmt *) $4;\n\t\t\t\t\tn->location = @1;\n\t\t\t\t\t$$ = (Node *) n;",
    "$$ = $1;","$$ = psprintf(\"$%d\", $1);","","","$$ = $1;","$$ = pstrdup($1);","$$ = pstrdup($1);","$$ = $1;",
    "$$ = pstrdup($1);","$$ = pstrdup($1);","$$ = $1;","$$ = pstrdup($1);","$$ = pstrdup($1);","$$ = pstrdup($1);","$$ = $1;","$$ = pstrdup($1);",
    "$$ = pstrdup($1);","$$ = pstrdup($1);","$$ = pstrdup($1);","$$ = $1;","$$ = pstrdup($1);","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","","","","","",
    "","","","",
];

