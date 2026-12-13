use clay_layout::{fit, fixed, grow, layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding}};

use crate::{api::{data_store::DataStore, fetch::{PollState, create_future, create_or_poll_future, fetch_json}, user_api::{LoginModel, LoginResult, RegisterModel, hash_password, request_login, request_register}}, app::{DataContext, RenderContext}, components::{button::{ButtonConfig, render_button}, input::render_input, tabs::render_tabs}, custom_clay_elements::{ClayScope, Dec, InputData}, state::{LoginTabs, StateBundle, UserLoggedInState, UserState}};

use crate::log;


pub fn render_login<'a>(clay: &mut ClayScope<'a>, render_context: RenderContext<'a>, state: StateBundle, data_context: DataContext){

    let login_tabs =  vec![
        (LoginTabs::Login, "Login"),
        (LoginTabs::Register, "Register"),
        ];

    let mut login_result: Option<LoginResult> = None;

    if     let UserState::LoggedOut(logged_out_state) = &state.cur_state.user_state 
        && let UserState::LoggedOut(next_logged_out_state) = &mut state.next_state.user_state
    {

        clay.with(Dec::new()
        .layout()
        .height(grow!())
        .width(fit!(400.0))
        .padding(Padding::horizontal(20))
        .direction(LayoutDirection::TopToBottom)
            .child_alignment(Alignment{ x: LayoutAlignmentX::Left, y: LayoutAlignmentY::Center })
            .child_gap(20)
            .end(), |c| {
                
                if let Some(new_tab) = render_tabs(c, &render_context, login_tabs, &logged_out_state.tab){
                    next_logged_out_state.tab = new_tab;
            }
            
            match logged_out_state.tab {
                LoginTabs::Login => {


                    c.text("Email:", render_context.style.default_text().end());

                    let maybe_new_value = render_input(c, &render_context, "input.email", InputData::from_str("text", "Email", ""), |e|{ 
                        e.layout()
                            .width(grow!())
                            .height(fixed!(render_context.style.default_text().font_size as f32 * 1.6))
                        .end();
                    });


                    if let Some(new_value) = maybe_new_value{
                        next_logged_out_state.login_model.email = new_value.clone();
                    }

                    c.text("Password:", render_context.style.default_text().end());

                    let maybe_new_value = render_input(c, &render_context, "input.password", InputData::from_str("password", "Password", ""), |e|{ 
                        e.layout()
                            .width(grow!())
                            .height(fixed!(render_context.style.default_text().font_size as f32 * 1.6))
                        .end();
                    });

                    if let Some(new_value) = maybe_new_value{
                        next_logged_out_state.login_model.password = new_value.clone();
                    }


                    let mut do_render_button = false;

                    match data_context.data_store.user.into_result() {
                        crate::api::fetch::PollResult::Idle => {
                            do_render_button = true;
                        },
                        crate::api::fetch::PollResult::Loading => {
                            c.text("Loading...", render_context.style.default_text().end());
                        },
                        crate::api::fetch::PollResult::Ok(r) => {

                           login_result = Some(r.clone());

                        },
                        crate::api::fetch::PollResult::Err(e) => {

                            // match e {
                            //     crate::api::fetch::FetchJsonErrors::NetworkError(js_value) => log!("Network error"),
                            //     crate::api::fetch::FetchJsonErrors::ValueError =>  log!("Request value error"),
                            //     crate::api::fetch::FetchJsonErrors::DeserializeError(error) =>  log!("Deserialize error"),
                            // }

                            c.text("Error with request", render_context.style.error_text().end());

                            do_render_button = true;
                        },
                    }

                    if do_render_button {

                        if render_button(c, "Login", &ButtonConfig::default(), &render_context.style.default_text(), &render_context.pointer_state){
                            
                            
                            let model = LoginModel {
                                email: logged_out_state.login_model.email.clone(),
                                passwordHash: hash_password(&logged_out_state.login_model.password.as_str(), &logged_out_state.login_model.email.as_str()),
                            };
                            
                            data_context.data_store.user = request_login(render_context.base_url, &model).into();
                            
                        }
                    }

                },
                LoginTabs::Register => {


                    c.text("Display Name:", render_context.style.default_text().end());

                    let maybe_new_value = render_input(c, &render_context, "input.display_name", InputData::from_str("text", "Name", ""), |e|{ 
                        e.layout()
                            .width(grow!())
                            .height(fixed!(render_context.style.default_text().font_size as f32 * 1.6))
                        .end();
                    });

                    if let Some(new_value) = maybe_new_value{
                        next_logged_out_state.register_model.display_name = new_value.clone();
                    }

                    c.text("Email:", render_context.style.default_text().end());

                    let maybe_new_value = render_input(c, &render_context, "input.email", InputData::from_str("text", "Name", ""), |e|{ 
                        e.layout()
                            .width(grow!())
                            .height(fixed!(render_context.style.default_text().font_size as f32 * 1.6))
                        .end();
                    });

                    if let Some(new_value) = maybe_new_value{
                        next_logged_out_state.register_model.email = new_value.clone();
                    }

                    c.text("Password:", render_context.style.default_text().end());

                    let maybe_new_value = render_input(c, &render_context, "input.password", InputData::from_str("password", "Password", ""), |e|{ 
                        e.layout()
                            .width(grow!())
                            .height(fixed!(render_context.style.default_text().font_size as f32 * 1.6))
                        .end();
                    });

                    if let Some(new_value) = maybe_new_value{
                        next_logged_out_state.register_model.password = new_value.clone();
                    }

                    let mut do_render_button = false;

                    match data_context.data_store.user.into_result() {
                        crate::api::fetch::PollResult::Idle => {
                            do_render_button = true;
                        },
                        crate::api::fetch::PollResult::Loading => {
                            c.text("Loading...", render_context.style.default_text().end());
                        },
                        crate::api::fetch::PollResult::Ok(r) => {

                           login_result = Some(r.clone());

                        },
                        crate::api::fetch::PollResult::Err(e) => {

                            // match e {
                            //     crate::api::fetch::FetchJsonErrors::NetworkError(js_value) => log!("Network error"),
                            //     crate::api::fetch::FetchJsonErrors::ValueError =>  log!("Request value error"),
                            //     crate::api::fetch::FetchJsonErrors::DeserializeError(error) =>  log!("Deserialize error"),
                            // }

                            c.text("Error with request", render_context.style.error_text().end());

                            do_render_button = true;
                        },
                    }

                    if do_render_button {

                        if render_button(c, "Register", &ButtonConfig::default(), &render_context.style.default_text(), &render_context.pointer_state){
                            
                            
                            let model = RegisterModel {
                                displayName:  logged_out_state.register_model.display_name.clone(),
                                email: logged_out_state.register_model.email.clone(),
                                passwordHash: hash_password(&logged_out_state.register_model.password.as_str(), &logged_out_state.register_model.email.as_str()),
                            };
                            
                            data_context.data_store.user = request_register(render_context.base_url, &model).into();
                            
                        }
                    }
                        

                },
            }
            
            
        });
        
    }

}